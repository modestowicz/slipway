import { createServer } from 'node:http';
import { DatabaseSync } from 'node:sqlite';
import { mkdirSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { validate } from '../web/shared/rules.js';

// Paths come from env or the script location, never from the working directory.
const HOST = process.env.HOST || '0.0.0.0';
const PORT = Number(process.env.PORT || 5173);
const DB_PATH = path.resolve(process.env.DB_PATH || path.join(import.meta.dirname, '..', 'data', 'slipway.db'));
const WEB_DIR = path.resolve(process.env.WEB_DIR || path.join(import.meta.dirname, '..', 'web'));

const SCHEMA = `
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS projects (
  id          INTEGER PRIMARY KEY,
  name        TEXT NOT NULL UNIQUE,
  path        TEXT NOT NULL,
  metadata    TEXT NOT NULL DEFAULT '{}',
  created_at  TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS features (
  id          INTEGER PRIMARY KEY,
  project_id  INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  name        TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  path        TEXT NOT NULL,
  metadata    TEXT NOT NULL DEFAULT '{}',
  created_at  TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at  TEXT NOT NULL DEFAULT (datetime('now')),
  UNIQUE (project_id, name)
);

CREATE TABLE IF NOT EXISTS phases (
  id          INTEGER PRIMARY KEY,
  feature_id  INTEGER NOT NULL REFERENCES features(id) ON DELETE CASCADE,
  name        TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  position    INTEGER NOT NULL,
  status      TEXT NOT NULL DEFAULT 'todo',
  created_at  TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);
`;

mkdirSync(path.dirname(DB_PATH), { recursive: true });
const db = new DatabaseSync(DB_PATH);
db.exec(SCHEMA);

// Older DBs have a CHECK on phases.status. SQLite cannot drop it in place, so rebuild the table;
// validate() is the only status check now, so adding a status needs no migration.
if (db.prepare("SELECT sql FROM sqlite_master WHERE name = 'phases'").get().sql.includes('CHECK')) {
  db.exec(`
    BEGIN;
    ALTER TABLE phases RENAME TO phases_old;
    ${SCHEMA.slice(SCHEMA.indexOf('CREATE TABLE IF NOT EXISTS phases'))}
    INSERT INTO phases (id, feature_id, name, description, position, status, created_at, updated_at)
      SELECT id, feature_id, name, description, position, status, created_at, updated_at FROM phases_old;
    DROP TABLE phases_old;
    COMMIT;
  `);
}

class HttpError extends Error {
  constructor(status, message) {
    super(message);
    this.status = status;
  }
}

// --- DB access ---

const SQLITE_CONSTRAINT_UNIQUE = 2067;

const fromDb = row => row && { ...row, ...(row.metadata !== undefined && { metadata: JSON.parse(row.metadata) }) };
const toDb = value => typeof value === 'object' ? JSON.stringify(value) : value;

const all = (sql, ...args) => db.prepare(sql).all(...args).map(fromDb);

function one(sql, ...args) {
  const row = db.prepare(sql).get(...args);
  if (!row) throw new HttpError(404, 'not found');
  return fromDb(row);
}

// Column names come from keys already checked by validate(), so they are safe to interpolate.
function insert(table, data) {
  const cols = Object.keys(data);
  const sql = `INSERT INTO ${table} (${cols.join(', ')}) VALUES (${cols.map(() => '?').join(', ')}) RETURNING *`;
  return fromDb(db.prepare(sql).get(...cols.map(c => toDb(data[c]))));
}

function update(table, id, data) {
  const cols = Object.keys(data);
  const sets = [...cols.map(c => `${c} = ?`), "updated_at = datetime('now')"].join(', ');
  return fromDb(db.prepare(`UPDATE ${table} SET ${sets} WHERE id = ? RETURNING *`).get(...cols.map(c => toDb(data[c])), id));
}

const remove = (table, id) => { db.prepare(`DELETE FROM ${table} WHERE id = ?`).run(id); };

const project = pid => one('SELECT * FROM projects WHERE id = ?', pid);
const feature = (pid, fid) => one('SELECT * FROM features WHERE id = ? AND project_id = ?', fid, project(pid).id);
const phase = (pid, fid, phid) => one('SELECT * FROM phases WHERE id = ? AND feature_id = ?', phid, feature(pid, fid).id);
const phasesOf = fid => all('SELECT * FROM phases WHERE feature_id = ? ORDER BY position, id', fid);

function check(kind, body, partial = false) {
  const error = validate(kind, body, partial);
  if (error) throw new HttpError(400, error);
  return body;
}

function newPhase(fid, body) {
  const data = { feature_id: fid, ...check('phase', body) };
  data.position ??= db.prepare('SELECT coalesce(max(position), 0) + 1 AS p FROM phases WHERE feature_id = ?').get(fid).p;
  return insert('phases', data);
}

// --- Routes: [method, pattern, handler(ids, body)] ---

const P = String.raw`/api/projects/(\d+)`;
const F = String.raw`${P}/features/(\d+)`;
const PH = String.raw`${F}/phases/(\d+)`;
const re = s => new RegExp(`^${s}$`);

const routes = [
  ['GET', re('/api/projects'), () => all('SELECT * FROM projects ORDER BY name')],
  ['POST', re('/api/projects'), (_, body) => insert('projects', check('project', body))],
  ['GET', re(P), ([pid]) => project(pid)],
  ['PATCH', re(P), ([pid], body) => update('projects', project(pid).id, check('project', body, true))],
  ['DELETE', re(P), ([pid]) => remove('projects', project(pid).id)],

  ['GET', re(`${P}/features`), ([pid]) => all('SELECT * FROM features WHERE project_id = ? ORDER BY name', project(pid).id)],
  ['POST', re(`${P}/features`), ([pid], body) => insert('features', { project_id: project(pid).id, ...check('feature', body) })],
  ['GET', re(F), ([pid, fid]) => ({ ...feature(pid, fid), phases: phasesOf(fid) })],
  ['PATCH', re(F), ([pid, fid], body) => update('features', feature(pid, fid).id, check('feature', body, true))],
  ['DELETE', re(F), ([pid, fid]) => remove('features', feature(pid, fid).id)],

  ['GET', re(`${F}/phases`), ([pid, fid]) => phasesOf(feature(pid, fid).id)],
  ['POST', re(`${F}/phases`), ([pid, fid], body) => newPhase(feature(pid, fid).id, body)],
  ['GET', re(PH), ([pid, fid, phid]) => phase(pid, fid, phid)],
  ['PATCH', re(PH), ([pid, fid, phid], body) => update('phases', phase(pid, fid, phid).id, check('phase', body, true))],
  ['DELETE', re(PH), ([pid, fid, phid]) => remove('phases', phase(pid, fid, phid).id)],
];

const STATUS_BY_METHOD = { POST: 201, DELETE: 204 };

// Open GET /api/events streams. Each gets a 'change' message after every successful write, so the UI refetches at once.
const streams = new Set();

function openStream(req, res) {
  res.writeHead(200, { 'Content-Type': 'text/event-stream', 'Cache-Control': 'no-cache' });
  res.write(': connected\n\n'); // flushes the headers, so the client sees the stream open
  streams.add(res);
  req.on('close', () => streams.delete(res));
}

async function readJson(req) {
  // A cross-site form or no-cors fetch can only send simple content types, so this blocks CSRF.
  if (!/^application\/json\b/i.test(req.headers['content-type'] ?? '')) throw new HttpError(415, 'Content-Type must be application/json');
  let text = '';
  req.setEncoding('utf8'); // decodes multi-byte characters split across chunks
  for await (const chunk of req) text += chunk;
  try {
    return JSON.parse(text);
  } catch {
    throw new HttpError(400, 'invalid JSON');
  }
}

async function handleApi(req, res, pathname) {
  if (pathname === '/api/events' && req.method === 'GET') return openStream(req, res);
  for (const [method, pattern, handler] of routes) {
    const match = pattern.exec(pathname);
    if (!match || method !== req.method) continue;
    const body = method === 'POST' || method === 'PATCH' ? await readJson(req) : undefined;
    const result = handler(match.slice(1).map(Number), body);
    // A stream that does not read is skipped: one pending change is enough, and its buffer must not grow without limit.
    if (method !== 'GET') for (const stream of streams) if (!stream.writableNeedDrain) stream.write('data: change\n\n');
    return send(res, STATUS_BY_METHOD[method] ?? 200, result);
  }
  throw new HttpError(404, 'not found');
}

// --- Static files ---

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.ico': 'image/x-icon',
};

async function handleStatic(req, res, pathname) {
  if (req.method !== 'GET' && req.method !== 'HEAD') throw new HttpError(404, 'not found');
  let decoded;
  try {
    decoded = decodeURIComponent(pathname);
  } catch {
    throw new HttpError(400, 'invalid path');
  }
  if (decoded.includes('\0')) throw new HttpError(400, 'invalid path');
  const file = path.resolve(WEB_DIR, '.' + (decoded.endsWith('/') ? decoded + 'index.html' : decoded));
  if (!file.startsWith(WEB_DIR + path.sep)) throw new HttpError(404, 'not found');
  let content;
  try {
    content = await readFile(file);
  } catch (err) {
    if (err.code === 'ENOENT' || err.code === 'EISDIR' || err.code === 'ENOTDIR') throw new HttpError(404, 'not found');
    throw err;
  }
  res.writeHead(200, { 'Content-Type': TYPES[path.extname(file)] ?? 'application/octet-stream' });
  res.end(req.method === 'HEAD' ? undefined : content);
}

// --- Server ---

function send(res, status, data) {
  if (status === 204) return res.writeHead(204).end();
  res.writeHead(status, { 'Content-Type': 'application/json' });
  res.end(JSON.stringify(data));
}

// Only loopback names are served, so a rebound DNS name (evil.com -> 127.0.0.1) cannot reach the API.
const LOCAL_HOSTS = ['localhost', '127.0.0.1', '[::1]'];

const server = createServer(async (req, res) => {
  try {
    if (!LOCAL_HOSTS.includes(URL.parse(`http://${req.headers.host}`)?.hostname)) throw new HttpError(403, 'host not allowed');
    const { pathname } = new URL(req.url, 'http://localhost');
    if (pathname === '/api' || pathname.startsWith('/api/')) await handleApi(req, res, pathname);
    else await handleStatic(req, res, pathname);
  } catch (err) {
    if (err instanceof HttpError) return send(res, err.status, { error: err.message });
    if (err.errcode === SQLITE_CONSTRAINT_UNIQUE) return send(res, 409, { error: 'name already exists' });
    console.error(err);
    send(res, 500, { error: 'internal error' });
  }
});

server.on('error', err => {
  console.error(err.code === 'EADDRINUSE' ? `port ${PORT} is already in use on ${HOST}` : err);
  process.exit(1);
});

server.listen(PORT, HOST, () => {
  const host = HOST.includes(':') ? `[${HOST}]` : HOST; // IPv6 literals need brackets in a URL
  console.log(`SLIPWAY_READY http://${host}:${server.address().port}`);
});

function shutdown() {
  server.close(() => {
    db.close();
    process.exit(0);
  });
  // Safe to drop open requests: DB writes are synchronous, so none is half done.
  server.closeAllConnections();
}
process.on('SIGTERM', shutdown);
process.on('SIGINT', shutdown);
