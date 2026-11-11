import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import http from 'node:http';
import net from 'node:net';

const APP = path.join(import.meta.dirname, '..', 'server', 'app.js');

// Starts the server on a free port with a temp DB and resolves once the ready line is printed.
async function start() {
  const dir = mkdtempSync(path.join(tmpdir(), 'slipway-'));
  const child = spawn(process.execPath, ['--disable-warning=ExperimentalWarning', APP], {
    env: { ...process.env, HOST: '127.0.0.1', PORT: '0', DB_PATH: path.join(dir, 'test.db') },
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  const base = await new Promise((resolve, reject) => {
    child.stdout.setEncoding('utf8');
    child.stdout.on('data', text => {
      const match = /SLIPWAY_READY (\S+)/.exec(text);
      if (match) resolve(match[1]);
    });
    child.on('exit', code => reject(new Error(`server exited with ${code}`)));
  });
  return { child, base };
}

const exited = child => new Promise(resolve => child.on('exit', code => resolve(code)));

async function api(base, method, url, body) {
  const res = await fetch(base + url, { method, body: body === undefined ? undefined : JSON.stringify(body) });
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
    const req = http.request(`${server.base}/api/projects/${project.body.id}/features`, { method: 'POST' }, resolve);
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

test('position outside the safe integer range is rejected', async () => {
  const project = await api(server.base, 'POST', '/api/projects', { name: 'big', path: '/r' });
  const feature = await api(server.base, 'POST', `/api/projects/${project.body.id}/features`, { name: 'f', path: '/w' });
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
