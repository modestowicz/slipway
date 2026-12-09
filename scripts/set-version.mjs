// Sets the app version in every manifest and lock file. Run from the repo root.
import { readFileSync, writeFileSync } from 'node:fs';

const version = process.argv[2];
if (process.argv.length !== 3 || !/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(version)) {
  console.error('usage: npm run version:set X.Y.Z');
  process.exit(1);
}

const fail = (file, what, why = 'not found') => {
  console.error(`${file}: ${what} ${why}`);
  process.exit(1);
};

const out = new Map();

// Edits the text in place to keep the file's own formatting, then parses it to check each field.
const json = (file, fields) => {
  let text = readFileSync(file, 'utf8');
  for (const [indent, path] of fields) {
    const re = new RegExp(`^(${indent}"version": ")[^"\\n]*(")`, 'm');
    if (!re.test(text)) fail(file, path);
    text = text.replace(re, `$1${version}$2`);
  }
  const data = JSON.parse(text);
  for (const [, path] of fields) {
    if (path.split('.').reduce((o, k) => o?.[k], data) !== version) fail(file, path, 'not updated');
  }
  out.set(file, text);
};

json('src-tauri/tauri.conf.json', [['  ', 'version']]);
json('package.json', [['  ', 'version']]);
// packages[""] is the only entry at 6 spaces before the dependencies, which follow it
json('package-lock.json', [['  ', 'version'], ['      ', 'packages..version']]);

for (const file of ['src-tauri/Cargo.toml', 'crates/slipway-core/Cargo.toml', 'crates/slipway-link/Cargo.toml', 'phone/wasm/Cargo.toml']) {
  const text = readFileSync(file, 'utf8');
  // the [package] table runs to the next table header
  const re = /^(\[package\]\r?\n(?:(?!\[)[^\n]*\n)*?version = ")[^"\n]*(")/m;
  if (!re.test(text)) fail(file, '[package] version');
  out.set(file, text.replace(re, `$1${version}$2`));
}

let lock = readFileSync('Cargo.lock', 'utf8');
for (const name of ['slipway-app', 'slipway-core', 'slipway-link', 'slipway-phone']) {
  const re = new RegExp(`^(name = "${name}"\\r?\\nversion = ")[^"\\n]*(")`, 'm');
  if (!re.test(lock)) fail('Cargo.lock', `${name} version`);
  lock = lock.replace(re, `$1${version}$2`);
}
out.set('Cargo.lock', lock);

for (const [file, text] of out) writeFileSync(file, text);
console.log(`version set to ${version}`);
