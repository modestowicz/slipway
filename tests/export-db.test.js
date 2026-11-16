import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { DatabaseSync } from 'node:sqlite';
import { mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

const script = path.join(import.meta.dirname, '..', 'scripts', 'export-db.js');

test('export writes the repos folder layout from a DB', t => {
  const dir = mkdtempSync(path.join(tmpdir(), 'slipway-export-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const dbPath = path.join(dir, 'slipway.db');
  const db = new DatabaseSync(dbPath);
  db.exec(`
    CREATE TABLE projects (id INTEGER PRIMARY KEY, name TEXT, path TEXT, metadata TEXT);
    CREATE TABLE features (id INTEGER PRIMARY KEY, project_id INTEGER, name TEXT, description TEXT, path TEXT, metadata TEXT);
    CREATE TABLE phases (id INTEGER PRIMARY KEY, feature_id INTEGER, name TEXT, description TEXT, position INTEGER, status TEXT);
    INSERT INTO projects VALUES (1, 'Example', '/r', '{"a":1}'), (2, 'My App', '/m', '{}');
    INSERT INTO features VALUES (1, 1, 'Layout mode', 'Plan', '/w', '{}'), (2, 1, 'layout-mode', 'Other', '/w2', '{}'), (3, 2, 'x', 'X', '/x', '{}');
    INSERT INTO phases VALUES (1, 1, 'Backend', 'Schema', 2, 'done'), (2, 1, 'Schema & DB', '', 1, 'inprogress'), (3, 1, 'UI', 'Tie', 2, 'todo');
  `);
  db.close();

  const out = path.join(dir, 'export');
  const stdout = execFileSync(process.execPath, ['--disable-warning=ExperimentalWarning', script, dbPath, out], { encoding: 'utf8' });
  assert.match(stdout, /project "My App" -> my-app/);
  assert.match(stdout, /feature "Layout mode" -> layout-mode\n/);
  assert.match(stdout, /feature "layout-mode" -> layout-mode-2/);

  assert.deepEqual(readdirSync(out).sort(), ['Example', 'Example-layout-mode', 'Example-layout-mode-2', 'my-app', 'my-app-x']);
  assert.equal(readFileSync(path.join(out, 'Example/backlog/meta.md'), 'utf8'), '');
  const feature = path.join(out, 'Example-layout-mode/backlog/layout-mode');
  assert.deepEqual(readdirSync(feature).sort(), ['10-schema-db.md', '20-backend.md', '30-ui.md', 'meta.md']);
  assert.equal(readFileSync(path.join(feature, 'meta.md'), 'utf8'), 'Plan\n');
  assert.equal(readFileSync(path.join(feature, '10-schema-db.md'), 'utf8'), '---\nstatus: inprogress\n---\n# Schema & DB\n');
  assert.equal(readFileSync(path.join(feature, '20-backend.md'), 'utf8'), '---\nstatus: done\n---\n# Backend\n\nSchema\n');

  // A second run does not overwrite the export.
  assert.throws(() => execFileSync(process.execPath, ['--disable-warning=ExperimentalWarning', script, dbPath, out], { stdio: 'pipe' }), /exists/);
});
