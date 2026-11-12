import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { start } from './server.js';
import http from 'node:http';
import net from 'node:net';
import { DatabaseSync } from 'node:sqlite';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

const exited = child => new Promise(resolve => child.on('exit', code => resolve(code)));

async function api(base, method, url, body) {
  const res = await fetch(base + url, { method, headers: { 'Content-Type': 'application/json' }, body: body === undefined ? undefined : JSON.stringify(body) });
  return { status: res.status, body: res.status === 204 ? null : await res.json() };
}

let server;
before(async () => { server = await start(); });
after(() => server.child.kill());

test('a multi-byte character split across body chunks is kept', async () => {
  const project = await api(server.base, 'POST', '/api/projects', { name: 'utf8', path: '/r' });
  const body = Buffer.from(JSON.stringify({ name: 'f', path: '/w', description: 'zażółć' }));
  const split = body.indexOf(Buffer.from('ż')) + 1;
  const res = await new Promise((resolve, reject) => {
    const req = http.request(`${server.base}/api/projects/${project.body.id}/features`, { method: 'POST', headers: { 'Content-Type': 'application/json' } }, resolve);
    req.on('error', reject);
    req.write(body.subarray(0, split));
    setTimeout(() => req.end(body.subarray(split)), 50);
  });
  let text = '';
  for await (const chunk of res) text += chunk;
  assert.equal(res.statusCode, 201);
  assert.equal(JSON.parse(text).description, 'zażółć');
});

test('a static path with a NUL byte is a client error', async () => {
  const res = await fetch(`${server.base}/foo%00.js`);
  assert.equal(res.status, 400);
});

test('the web UI is served at /', async () => {
  const res = await fetch(`${server.base}/`);
  assert.equal(res.status, 200);
  assert.match(res.headers.get('content-type'), /^text\/html/);
  assert.match(await res.text(), /<script type="module" src="app.js">/);
});

test('position outside the safe integer range is rejected', async () => {
  const project = await api(server.base, 'POST', '/api/projects', { name: 'big', path: '/r' });
  const feature = await api(server.base, 'POST', `/api/projects/${project.body.id}/features`, { name: 'f', path: '/w', description: 'd' });
  const res = await api(server.base, 'POST', `/api/projects/${project.body.id}/features/${feature.body.id}/phases`, { name: 'p', position: 2 ** 53 });
  assert.equal(res.status, 400);
});

test('SIGINT exits even while a request is still open', async () => {
  const { child, base } = await start();
  const socket = net.connect(new URL(base).port, '127.0.0.1');
  socket.on('error', () => {});
  socket.write('POST /api/projects HTTP/1.1\r\nHost: x\r\nContent-Length: 100\r\n\r\n{');
  await new Promise(resolve => setTimeout(resolve, 100));
  const code = exited(child);
  child.kill('SIGINT');
  const timeout = new Promise(resolve => setTimeout(() => resolve('timeout'), 2000).unref());
  const result = await Promise.race([code, timeout]);
  if (result === 'timeout') child.kill('SIGKILL');
  socket.destroy();
  assert.equal(result, 0);
});

// Creates a project and one feature under it. Names must be unique, because tests share one server.
async function seed(name) {
  const project = await api(server.base, 'POST', '/api/projects', { name, path: `/repo/${name}` });
  assert.equal(project.status, 201, `seed project ${name}`);
  const feature = await api(server.base, 'POST', `/api/projects/${project.body.id}/features`, { name: 'f', path: `/wt/${name}`, description: 'd' });
  assert.equal(feature.status, 201, `seed feature ${name}`);
  const pid = project.body.id, fid = feature.body.id;
  return { pid, fid, P: `/api/projects/${pid}`, F: `/api/projects/${pid}/features/${fid}` };
}

test('the ready line is printed after the socket is bound', async () => {
  // A fresh server: the shared one has served requests before this test runs.
  const { child, base } = await start();
  try {
    assert.equal((await fetch(`${base}/api/projects`)).status, 200);
  } finally {
    child.kill();
  }
});

test('project CRUD', async () => {
  const created = await api(server.base, 'POST', '/api/projects', { name: 'crud', path: '/r', metadata: { a: 1 } });
  assert.equal(created.status, 201);
  assert.deepEqual(created.body.metadata, { a: 1 });
  const url = `/api/projects/${created.body.id}`;

  assert.ok((await api(server.base, 'GET', '/api/projects')).body.some(p => p.id === created.body.id));
  assert.equal((await api(server.base, 'GET', url)).body.name, 'crud');

  const patched = await api(server.base, 'PATCH', url, { path: '/r2' });
  assert.equal(patched.status, 200);
  assert.equal(patched.body.path, '/r2');
  assert.equal(patched.body.name, 'crud');

  assert.equal((await api(server.base, 'DELETE', url)).status, 204);
  assert.equal((await api(server.base, 'GET', url)).status, 404);
});

test('feature CRUD, and GET returns its phases', async () => {
  const { P } = await seed('fcrud');
  const created = await api(server.base, 'POST', `${P}/features`, { name: 'g', path: '/w', description: 'd', metadata: { b: 2 } });
  assert.equal(created.status, 201);
  assert.equal(created.body.description, 'd');
  const url = `${P}/features/${created.body.id}`;

  const list = await api(server.base, 'GET', `${P}/features`);
  assert.deepEqual(list.body.map(f => f.name), ['f', 'g']);
  assert.equal(list.body[0].phases, undefined);

  await api(server.base, 'POST', `${url}/phases`, { name: 'p' });
  const got = await api(server.base, 'GET', url);
  assert.deepEqual(got.body.metadata, { b: 2 });
  assert.deepEqual(got.body.phases.map(p => p.name), ['p']);

  const patched = await api(server.base, 'PATCH', url, { description: 'new', metadata: {} });
  assert.equal(patched.body.description, 'new');
  assert.deepEqual(patched.body.metadata, {});

  assert.equal((await api(server.base, 'DELETE', url)).status, 204);
  assert.equal((await api(server.base, 'GET', url)).status, 404);
});

test('phase CRUD with default position and sort order', async () => {
  const { F } = await seed('phcrud');
  const a = await api(server.base, 'POST', `${F}/phases`, { name: 'a' });
  assert.equal(a.status, 201);
  assert.equal(a.body.position, 1);
  assert.equal(a.body.status, 'todo');
  assert.equal((await api(server.base, 'POST', `${F}/phases`, { name: 'b', position: 10 })).body.position, 10);
  assert.equal((await api(server.base, 'POST', `${F}/phases`, { name: 'c' })).body.position, 11);
  await api(server.base, 'POST', `${F}/phases`, { name: 'd', position: 0, status: 'done' });

  assert.deepEqual((await api(server.base, 'GET', `${F}/phases`)).body.map(p => p.name), ['d', 'a', 'b', 'c']);

  const url = `${F}/phases/${a.body.id}`;
  assert.equal((await api(server.base, 'GET', url)).body.name, 'a');
  const patched = await api(server.base, 'PATCH', url, { status: 'inprogress', description: 'x' });
  assert.equal(patched.body.status, 'inprogress');
  assert.equal(patched.body.description, 'x');
  assert.equal((await api(server.base, 'PATCH', url, { status: 'blocked' })).body.status, 'blocked');

  assert.equal((await api(server.base, 'DELETE', url)).status, 204);
  assert.equal((await api(server.base, 'GET', url)).status, 404);
});

test('deleting a project cascades to its features and phases', async () => {
  const { P, F, fid } = await seed('cascade');
  const phase = (await api(server.base, 'POST', `${F}/phases`, { name: 'p' })).body;
  assert.equal((await api(server.base, 'DELETE', P)).status, 204);
  assert.equal((await api(server.base, 'GET', F)).status, 404);

  // SQLite reuses the freed max rowid, so an orphan phase would reappear under the new feature.
  const other = await seed('cascade2');
  assert.equal(other.fid, fid);
  assert.equal((await api(server.base, 'GET', `${other.F}/phases/${phase.id}`)).status, 404);
});

test('deleting a feature cascades to its phases', async () => {
  const { P, F, fid } = await seed('fcascade');
  const phase = (await api(server.base, 'POST', `${F}/phases`, { name: 'p' })).body;
  assert.equal((await api(server.base, 'DELETE', F)).status, 204);
  const g = (await api(server.base, 'POST', `${P}/features`, { name: 'g', path: '/w', description: 'd' })).body;
  assert.equal(g.id, fid);
  assert.equal((await api(server.base, 'GET', `${P}/features/${g.id}/phases/${phase.id}`)).status, 404);
});

test('children are scoped to their parent', async () => {
  const a = await seed('scope-a');
  const b = await seed('scope-b');
  const phase = (await api(server.base, 'POST', `${a.F}/phases`, { name: 'p' })).body;

  assert.equal((await api(server.base, 'GET', `${b.P}/features/${a.fid}`)).status, 404);
  assert.equal((await api(server.base, 'PATCH', `${b.P}/features/${a.fid}`, { name: 'x' })).status, 404);
  assert.equal((await api(server.base, 'DELETE', `${b.P}/features/${a.fid}`)).status, 404);
  assert.equal((await api(server.base, 'GET', `${b.P}/features/${a.fid}/phases`)).status, 404);
  assert.equal((await api(server.base, 'POST', `${b.P}/features/${a.fid}/phases`, { name: 'x' })).status, 404);
  assert.equal((await api(server.base, 'GET', `${b.F}/phases/${phase.id}`)).status, 404);
  assert.equal((await api(server.base, 'PATCH', `${b.F}/phases/${phase.id}`, { name: 'x' })).status, 404);
  assert.equal((await api(server.base, 'DELETE', `${b.F}/phases/${phase.id}`)).status, 404);
  assert.equal((await api(server.base, 'GET', `${a.F}/phases/${phase.id}`)).status, 200);
});

test('unknown paths and wrong methods are 404', async () => {
  assert.equal((await api(server.base, 'GET', '/api/nope')).status, 404);
  assert.equal((await api(server.base, 'PUT', '/api/projects')).status, 404);
  assert.equal((await api(server.base, 'GET', '/api/projects/999999')).status, 404);
});

test('invalid bodies are rejected with 400', async () => {
  const { P, F } = await seed('valid');
  const cases = [
    ['POST', '/api/projects', { name: 'x' }],
    ['POST', '/api/projects', { name: '  ', path: '/r' }],
    ['POST', '/api/projects', { name: 'x', path: '/r', metadata: [] }],
    ['POST', '/api/projects', { name: 'x', path: '/r', extra: 1 }],
    ['POST', '/api/projects', [1]],
    ['PATCH', P, { path: '' }],
    ['POST', `${P}/features`, { name: 'x', path: '/w', description: 1 }],
    ['POST', `${P}/features`, { name: 'x', path: '/w' }],
    ['POST', `${P}/features`, { name: 'x', path: '/w', description: '  ' }],
    ['POST', `${F}/phases`, { name: 'x', status: 'archived' }],
    ['POST', `${F}/phases`, { name: 'x', position: 1.5 }],
    ['PATCH', F, { phases: [] }],
  ];
  for (const [method, url, body] of cases) {
    const res = await api(server.base, method, url, body);
    assert.equal(res.status, 400, `${method} ${url} ${JSON.stringify(body)}`);
    assert.equal(typeof res.body.error, 'string');
  }

  const res = await fetch(`${server.base}/api/projects`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{' });
  assert.equal(res.status, 400);
  assert.deepEqual(await res.json(), { error: 'invalid JSON' });
});

test('duplicate names are rejected with 409', async () => {
  const { P } = await seed('dup');
  assert.equal((await api(server.base, 'POST', '/api/projects', { name: 'dup', path: '/r' })).status, 409);
  assert.equal((await api(server.base, 'POST', `${P}/features`, { name: 'f', path: '/w', description: 'd' })).status, 409);
  const other = await seed('dup2');
  assert.equal((await api(server.base, 'PATCH', other.P, { name: 'dup' })).status, 409);
  // The same feature name is fine in another project.
  assert.equal((await api(server.base, 'GET', other.F)).body.name, 'f');
});

test('a write without a JSON content type is rejected, so cross-site simple requests fail', async () => {
  const res = await fetch(`${server.base}/api/projects`, {
    method: 'POST', headers: { 'Content-Type': 'text/plain' }, body: JSON.stringify({ name: 'csrf', path: '/r' }),
  });
  assert.equal(res.status, 415);
  assert.equal((await api(server.base, 'GET', '/api/projects')).body.some(p => p.name === 'csrf'), false);
});

test('a request for a non-local host name is rejected, so DNS rebinding fails', async () => {
  const status = host => new Promise((resolve, reject) => {
    http.get(`${server.base}/api/projects`, { headers: { Host: host } }, res => { res.resume(); resolve(res.statusCode); }).on('error', reject);
  });
  assert.equal(await status('evil.com:8000'), 403);
  assert.equal(await status('localhost:8000'), 200);
  assert.equal(await status('[::1]:8000'), 200);
});

test('a write sends a change event to open event streams', async () => {
  const controller = new AbortController();
  const res = await fetch(`${server.base}/api/events`, { signal: controller.signal });
  assert.match(res.headers.get('content-type'), /^text\/event-stream/);
  const reader = res.body.pipeThrough(new TextDecoderStream()).getReader();
  assert.equal((await reader.read()).value, ': connected\n\n');
  await api(server.base, 'POST', '/api/projects', { name: 'events', path: '/r' });
  assert.equal((await reader.read()).value, 'data: change\n\n');
  controller.abort();
});

test('a DB with the old status CHECK is migrated and keeps its phases', async () => {
  const dir = mkdtempSync(path.join(tmpdir(), 'slipway-old-'));
  const dbPath = path.join(dir, 'old.db');
  const old = new DatabaseSync(dbPath);
  old.exec(`
    CREATE TABLE projects (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE, path TEXT NOT NULL, metadata TEXT NOT NULL DEFAULT '{}',
      created_at TEXT NOT NULL DEFAULT (datetime('now')), updated_at TEXT NOT NULL DEFAULT (datetime('now')));
    CREATE TABLE features (id INTEGER PRIMARY KEY, project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
      name TEXT NOT NULL, description TEXT NOT NULL DEFAULT '', path TEXT NOT NULL, metadata TEXT NOT NULL DEFAULT '{}',
      created_at TEXT NOT NULL DEFAULT (datetime('now')), updated_at TEXT NOT NULL DEFAULT (datetime('now')), UNIQUE (project_id, name));
    CREATE TABLE phases (id INTEGER PRIMARY KEY, feature_id INTEGER NOT NULL REFERENCES features(id) ON DELETE CASCADE,
      name TEXT NOT NULL, description TEXT NOT NULL DEFAULT '', position INTEGER NOT NULL,
      status TEXT NOT NULL DEFAULT 'todo' CHECK (status IN ('todo', 'inprogress', 'done')),
      created_at TEXT NOT NULL DEFAULT (datetime('now')), updated_at TEXT NOT NULL DEFAULT (datetime('now')));
    INSERT INTO projects (id, name, path) VALUES (1, 'p', '/r');
    INSERT INTO features (id, project_id, name, path) VALUES (1, 1, 'f', '/w');
    INSERT INTO phases (id, feature_id, name, position, status) VALUES (7, 1, 'kept', 3, 'done');
  `);
  old.close();

  const migrated = await start({ DB_PATH: dbPath });
  try {
    const url = '/api/projects/1/features/1/phases/7';
    const phase = (await api(migrated.base, 'GET', url)).body;
    assert.equal(phase.name, 'kept');
    assert.equal(phase.status, 'done');
    assert.equal((await api(migrated.base, 'PATCH', url, { status: 'blocked' })).body.status, 'blocked');
  } finally {
    migrated.child.kill();
    rmSync(dir, { recursive: true, force: true });
  }
});
