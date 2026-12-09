import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '../..');
const script = join(root, 'scripts/set-version.mjs');
const TOMLS = ['src-tauri/Cargo.toml', 'crates/slipway-core/Cargo.toml', 'crates/slipway-link/Cargo.toml', 'phone/wasm/Cargo.toml'];
const FILES = ['src-tauri/tauri.conf.json', 'package.json', 'package-lock.json', 'Cargo.lock', ...TOMLS];

function copy() {
  const dir = mkdtempSync(join(tmpdir(), 'set-version-'));
  for (const f of FILES) cpSync(join(root, f), join(dir, f));
  return dir;
}

const read = (dir, f) => readFileSync(join(dir, f), 'utf8');
const json = (dir, f) => JSON.parse(read(dir, f));

test('sets the version in every file', (t) => {
  const dir = copy();
  t.after(() => rmSync(dir, { recursive: true }));
  const out = execFileSync('node', [script, '1.2.3'], { cwd: dir, encoding: 'utf8' });
  assert.equal(out, 'version set to 1.2.3\n');
  assert.equal(json(dir, 'src-tauri/tauri.conf.json').version, '1.2.3');
  assert.equal(json(dir, 'package.json').version, '1.2.3');
  const lock = json(dir, 'package-lock.json');
  assert.equal(lock.version, '1.2.3');
  assert.equal(lock.packages[''].version, '1.2.3');
  for (const f of TOMLS) assert.match(read(dir, f), /^\[package\]\n[^[]*?^version = "1\.2\.3"$/m, f);
  assert.match(read(dir, 'src-tauri/Cargo.toml'), /^serde = \{ version = "1",/m);
  for (const name of ['slipway-app', 'slipway-core', 'slipway-link', 'slipway-phone']) {
    assert.ok(read(dir, 'Cargo.lock').includes(`name = "${name}"\nversion = "1.2.3"\n`), name);
  }
  assert.ok(read(dir, 'package.json').endsWith('}\n'));
});

test('rejects a bad version and changes nothing', (t) => {
  const dir = copy();
  t.after(() => rmSync(dir, { recursive: true }));
  for (const bad of ['1.2', '0.01.0']) {
    assert.throws(() => execFileSync('node', [script, bad], { cwd: dir, stdio: 'pipe' }), /usage: npm run version:set X\.Y\.Z/, bad);
  }
  for (const f of FILES) assert.equal(read(dir, f), read(root, f), f);
});

test('writes nothing when a field is missing', (t) => {
  const dir = copy();
  t.after(() => rmSync(dir, { recursive: true }));
  const toml = join(dir, 'phone/wasm/Cargo.toml');
  writeFileSync(toml, read(dir, 'phone/wasm/Cargo.toml').replace(/^version = .*\n/m, ''));
  assert.throws(() => execFileSync('node', [script, '1.2.3'], { cwd: dir, stdio: 'pipe' }), /phone\/wasm\/Cargo\.toml/);
  for (const f of FILES.filter((f) => f !== 'phone/wasm/Cargo.toml')) assert.equal(read(dir, f), read(root, f), f);
});
