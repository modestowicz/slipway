// Tests for web/import.js: the import file schema, prompt and checks.
import { test } from 'node:test';
import assert from 'node:assert/strict';

// shared.js builds its markdown renderer from the vendored global at load.
globalThis.marked = { Marked: class { parse() { return ''; } } };
const { SCHEMA, PROMPT, parseImport } = await import('../../web/import.js');

const errors = data => parseImport(typeof data === 'string' ? data : JSON.stringify(data)).errors;
const feature = (more = {}) => ({ name: 'Feature', description: 'Plan', ...more });

test('a valid file gives the resolved plan', () => {
  const { plan, errors } = parseImport(JSON.stringify({
    name: 'recipe-box',
    description: 'Recipes',
    features: [
      { name: '  Recipe\tStorage! ', description: 'Store', phases: [{ name: 'Schema', description: 'Tables', status: 'done' }, { name: 'Café API' }] },
      { name: 'Search', description: 'Find' },
    ],
  }));
  assert.deepEqual(errors, []);
  assert.deepEqual(plan, {
    name: 'recipe-box',
    description: 'Recipes',
    features: [
      { name: 'recipe-storage', title: 'Recipe Storage!', description: 'Store', phases: [
        { file: '10-schema.md', name: 'Schema', description: 'Tables', status: 'done' },
        { file: '20-cafe-api.md', name: 'Café API', description: '', status: 'todo' },
      ] },
      { name: 'search', title: 'Search', description: 'Find', phases: [] },
    ],
  });
  assert.deepEqual(parseImport('{"name":"p","features":[]}').plan, { name: 'p', description: '', features: [] });
});

test('the prompt holds the schema', () => {
  assert.ok(PROMPT.includes(JSON.stringify(SCHEMA, null, 2)));
  assert.ok(PROMPT.includes('"$schema"'));
});

test('each error names its path', () => {
  assert.match(errors('{nope')[0], /^file: not valid JSON: /);
  assert.deepEqual(errors([]), ['file: must be an object']);
  assert.deepEqual(errors({}), ['name: required', 'features: required']);
  assert.deepEqual(errors({ name: 1, features: {} }), ['name: must be a string', 'features: must be an array']);
  assert.deepEqual(errors({ name: 'p', features: [], extra: 1 }), ['extra: unknown key']);
  assert.deepEqual(errors({ name: '-p', features: [] }), ['name: must start with a Latin letter or digit and hold only letters, digits, ".", "_" or "-"']);
  assert.deepEqual(errors({ name: 'p', features: ['x'] }), ['features[0]: must be an object']);
  assert.deepEqual(errors({ name: 'p', features: [{ name: 'F', desc: 'x' }] }), ['features[0].desc: unknown key', 'features[0].description: required']);
  assert.deepEqual(errors({ name: 'p', features: [feature({ name: 'a\nb' })] }), ['features[0].name: must be one line']);
  assert.deepEqual(errors({ name: 'p', features: [feature({ name: 'a'.repeat(101) })] }), ['features[0].name: must be at most 100 characters']);
  assert.deepEqual(errors({ name: 'p', features: [feature({ name: '!!!' })] }), ['features[0].name: needs a Latin letter or digit']);
  assert.deepEqual(errors({ name: 'p', features: [feature({ name: 'My App' }), feature(), feature({ name: 'my-app' })] }),
    ['features[2].name: gives the same folder as features[0]: my-app']);
  assert.deepEqual(errors({ name: 'p', features: [feature({ description: '  ' })] }), ['features[0].description: must not be empty']);
  assert.deepEqual(errors({ name: 'p', features: [feature({ phases: [{ name: 'a\nb' }] })] }), ['features[0].phases[0].name: must be one line']);
  assert.deepEqual(errors({ name: 'p', features: [feature({ phases: [{ name: '…' }] })] }), ['features[0].phases[0].name: needs a Latin letter or digit']);
  assert.deepEqual(errors({ name: 'p', features: [feature({ phases: [{ name: 'P', status: 'later' }] })] }),
    ['features[0].phases[0].status: must be one of todo, inprogress, blocked, done']);
  assert.deepEqual(errors({ name: 'p', features: [feature({ phases: [{ title: 'P' }] })] }),
    ['features[0].phases[0].title: unknown key', 'features[0].phases[0].name: required']);
});

test('several errors are all listed', () => {
  assert.deepEqual(errors({ name: '', features: [feature({ name: '!' }), feature({ phases: [{ name: 'P', status: 'x' }] })] }), [
    'name: must start with a Latin letter or digit and hold only letters, digits, ".", "_" or "-"',
    'features[0].name: needs a Latin letter or digit',
    'features[1].phases[0].status: must be one of todo, inprogress, blocked, done',
  ]);
});

test('a file with a UTF-8 byte order mark is read', () => {
  assert.deepEqual(errors('﻿' + JSON.stringify({ name: 'shop', features: [feature()] })), []);
});
