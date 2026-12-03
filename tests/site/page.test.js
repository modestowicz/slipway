// Checks the product page in site/ against the release workflow and the files the Pages site serves.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const root = join(import.meta.dirname, '../..');
const page = readFileSync(join(root, 'site/index.html'), 'utf8');
const release = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');

test('every release asset has a latest-download link', () => {
  // `assets: <glob>=<name> ...` lines of the build matrix.
  const names = [...release.matchAll(/^\s*assets: (.+)$/gm)].flatMap(m => m[1].split(' ').map(p => p.split('=')[1]));
  assert.equal(names.length, 6);
  for (const name of names) {
    assert.ok(page.includes(`href="https://github.com/modestowicz/slipway/releases/latest/download/${name}"`), name);
  }
  // The download button's script names assets too.
  for (const [name] of page.matchAll(/Slipway-[\w.-]+\.(?:dmg|exe|AppImage|deb)/gi)) {
    assert.ok(names.includes(name), name);
  }
});

test('every fragment link has a target', () => {
  const ids = new Set([...page.matchAll(/ id="([^"]+)"/g)].map(m => m[1]));
  for (const [, id] of page.matchAll(/href="#([^"]+)"/g)) assert.ok(ids.has(id), id);
});

test('every local src and href points to a published file', () => {
  // The Pages site holds site/'s contents at its root, next to web/ and phone/.
  const refs = [...page.matchAll(/(?:src|href|srcset)="([^"]+)"/g)].map(m => m[1])
    .filter(r => !/^(https?:|#|mailto:)/.test(r));
  assert.ok(refs.length > 5);
  for (const ref of refs) {
    const path = ref === './' ? 'index.html' : ref.endsWith('/') ? ref + 'index.html' : ref;
    const file = path.startsWith('web/') || path.startsWith('phone/') ? join(root, path) : join(root, 'site', path);
    assert.ok(existsSync(file), ref);
  }
});
