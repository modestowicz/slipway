// The phone WASM (`npm run build:phone`) against the test server in `slipway-link`, over a local relay.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { createInterface } from "node:readline";

const pkg = new URL("../../phone/pkg/", import.meta.url);
const built = existsSync(new URL("slipway_phone_bg.wasm", pkg));

async function server(t) {
  const proc = spawn("cargo", ["run", "-q", "-p", "slipway-link", "--example", "test-server"], {
    stdio: ["ignore", "pipe", "inherit"],
  });
  t.after(() => proc.kill());
  const { value } = await createInterface({ input: proc.stdout })[Symbol.asyncIterator]().next();
  assert.ok(value, "test-server printed no ticket");
  return value;
}

/** Resolves once `pred(text)` holds for the text received so far. */
function collect() {
  let text = "";
  const waits = [];
  const onData = (bytes) => {
    text += new TextDecoder().decode(bytes);
    for (const w of waits.splice(0)) w.pred(text) ? w.resolve() : waits.push(w);
  };
  const until = (pred) => new Promise((resolve) => (pred(text) ? resolve() : waits.push({ pred, resolve })));
  return { onData, until };
}

test("pairs, reconnects, calls, gets events, runs a terminal", { skip: !built && "phone/pkg not built", timeout: 300_000 }, async (t) => {
  const wasm = await import(new URL("slipway_phone.js", pkg));
  await wasm.default({ module_or_path: readFileSync(new URL("slipway_phone_bg.wasm", pkg)) });
  const ticket = await server(t);
  const key = wasm.generateKey();
  assert.equal(key.length, 32);

  await assert.rejects(wasm.connect(wasm.generateKey(), ticket.replace(/\.\w+$/, ".aaaaaaaaaaaaaaaaaaaaaaaaaa")), (e) => e === "not paired");
  await assert.rejects(wasm.connect(key, ticket.slice(0, -3)), (e) => e === "invalid pairing ticket");
  const paired = await wasm.connect(key, ticket, "Node");
  const address = paired.address;
  assert.match(address, /^endpoint/);
  const closed = new Promise((resolve) => paired.onClose(resolve));
  await paired.close();
  assert.equal(typeof (await closed), "string");

  const session = await wasm.connect(key, address);
  const events = [];
  await session.onEvent((e) => events.push(e));
  assert.deepEqual(await session.call("echo", { a: [1, "b"] }), { a: [1, "b"] });
  await assert.rejects(session.call("echo", () => {}), (e) => e === "args are not JSON");
  await assert.rejects(session.call("merge_feature", {}), (e) => e === "not allowed from a phone: merge_feature");
  while (!events.length) await new Promise((r) => setTimeout(r, 10));
  assert.deepEqual(events[0], { event: "change", payload: { a: [1, "b"] } });

  const out = collect();
  const term = await session.terminal("p", "f", 80, 24, out.onData);
  await out.until((s) => s.includes("p/f 80x24"));
  await term.write(new TextEncoder().encode("hi there"));
  await out.until((s) => s.includes("hi there"));
  await term.resize(40, 10);
  await out.until((s) => s.includes("resize 40x10"));
  await term.write(new Uint8Array([4]));
  assert.equal(await term.exited, 3);

  const detached = await session.terminal("p", "f", 80, 24, () => {});
  await detached.close();
  assert.equal(await detached.exited, null);
  await session.close();
});
