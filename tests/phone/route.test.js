// The phone app's pure helpers.
import { test } from "node:test";
import assert from "node:assert/strict";
import { parseRoute, featureHash, phaseHash, pairTicket, defaultName } from "../../phone/route.js";

test("parses routes", () => {
  assert.deepEqual(parseRoute(""), { view: "projects" });
  assert.deepEqual(parseRoute("#/elsewhere"), { view: "projects" });
  assert.deepEqual(parseRoute("#/projects/p"), { view: "features", project: "p", archived: false });
  assert.deepEqual(parseRoute("#/projects/p/archive"), { view: "features", project: "p", archived: true });
  assert.deepEqual(parseRoute("#/projects/p/new"), { view: "new", project: "p" });
  assert.deepEqual(parseRoute("#/projects/p/features/f"), { view: "feature", project: "p", archived: false, feature: "f" });
  assert.deepEqual(parseRoute("#/projects/p/archive/f"), { view: "feature", project: "p", archived: true, feature: "f" });
  assert.deepEqual(parseRoute("#/projects/p/features/f/terminal"), { view: "terminal", project: "p", feature: "f" });
  assert.deepEqual(parseRoute("#/projects/p/features/f/edit"), { view: "edit", project: "p", feature: "f" });
  assert.deepEqual(parseRoute("#/projects/p/features/f/merge"), { view: "merge", project: "p", feature: "f" });
  assert.deepEqual(parseRoute("#/projects/p/features/f/remove"), { view: "remove", project: "p", feature: "f" });
  // A merged feature has no terminal and cannot be edited, merged or removed.
  for (const action of ["terminal", "edit", "merge", "remove"]) {
    assert.deepEqual(parseRoute(`#/projects/p/archive/f/${action}`), { view: "feature", project: "p", archived: true, feature: "f" });
  }
  assert.deepEqual(parseRoute(phaseHash("p", "f", true, "10 a#b.md")), { view: "phase", project: "p", archived: true, feature: "f", phase: "10 a#b.md" });
  assert.equal(featureHash("p", "f"), "#/projects/p/features/f");
});

test("reads pairing URLs", () => {
  assert.equal(pairTicket("https://x.example/phone/#pair=abc.def"), "abc.def");
  assert.equal(pairTicket(" #pair=abc.def \n"), "abc.def");
  assert.equal(pairTicket("https://x.example/phone/"), null);
  assert.equal(pairTicket("#pair="), null);
});

test("names the device", () => {
  assert.equal(defaultName("Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)"), "iPhone");
  assert.equal(defaultName("Mozilla/5.0 (Linux; Android 15; Pixel 9)"), "Android");
  assert.equal(defaultName("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)"), "");
});
