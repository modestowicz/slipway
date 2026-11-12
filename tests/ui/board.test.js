// Drives the web UI in a Chrome reached over CDP (CHROME_CDP_HOST, CHROME_CDP_PORT); run with `npm run test:ui`.
// Chrome opens DEV_SERVER_URL, which the host maps to port 5173 here, so the dev server must be stopped first.
import { test, before, after, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { lookup } from 'node:dns/promises';
import { start } from '../server.js';

// playwright-core is installed globally and found through NODE_PATH, which only CommonJS require reads.
const { chromium } = createRequire(import.meta.url)('playwright-core');

const { DEV_SERVER_URL } = process.env;
let server, local, browser, context, page;

before(async () => {
  const host = process.env.CHROME_CDP_HOST;
  if (!host || !DEV_SERVER_URL) throw new Error('CHROME_CDP_HOST and DEV_SERVER_URL must be set');
  // Chrome rejects DevTools requests whose Host header is a name other than localhost.
  const { address } = await lookup(host, { family: 4 }); // an IPv6 answer would need brackets, and Chrome listens on IPv4
  browser = await chromium.connectOverCDP(`http://${address}:${process.env.CHROME_CDP_PORT || 9222}`);
  // A temp DB keeps test data out of data/slipway.db; 0.0.0.0 so the published port reaches it.
  server = await start({ HOST: '0.0.0.0', PORT: '5173' });
  local = `http://127.0.0.1:${new URL(server.base).port}`; // 0.0.0.0 is not an allowed Host header
});

after(async () => {
  await browser?.close();
  server?.child.kill();
});

beforeEach(async () => {
  context = await browser.newContext({ viewport: { width: 1280, height: 800 } });
  page = await context.newPage();
});

afterEach(() => context.close());

async function api(method, url, body) {
  const res = await fetch(local + url, { method, headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
  const data = await res.json();
  if (!res.ok) throw new Error(`${method} ${url}: ${data.error}`);
  return data;
}

let seeds = 0;

// Seeds a project with one feature through the API and opens its board.
async function openBoard(phases = []) {
  const project = await api('POST', '/api/projects', { name: `Seeded ${++seeds}`, path: '/repo' });
  const feature = await api('POST', `/api/projects/${project.id}/features`, { name: 'Login', path: '/repo-login', description: 'Sign in' });
  for (const phase of phases) await api('POST', `/api/projects/${project.id}/features/${feature.id}/phases`, phase);
  await page.goto(`${DEV_SERVER_URL}/#/projects/${project.id}/features/${feature.id}`);
  return { project, feature };
}

const column = name => page.locator('.column', { has: page.getByRole('heading', { name: new RegExp(`^${name}`) }) });
const card = name => page.locator('.card', { hasText: name });

async function fill(fields) {
  for (const [label, value] of Object.entries(fields)) await page.getByLabel(label, { exact: true }).fill(value);
  await page.getByRole('button', { name: 'Save' }).click();
}

test('a project, feature and phase can be created from an empty board', async () => {
  await page.goto(DEV_SERVER_URL);
  await page.getByRole('button', { name: 'New project' }).first().click();
  await fill({ Name: 'Slipway', Path: '/repo/slipway' });
  await page.getByRole('main').getByRole('button', { name: 'New feature' }).click();
  await fill({ Name: 'Dark mode', Path: '/repo/slipway-dark', Description: 'Theme toggle' });
  await page.getByRole('button', { name: 'New phase' }).first().click();
  await fill({ Name: 'Add tokens' });

  assert.equal(await page.locator('#project-select option:checked').textContent(), 'Slipway');
  assert.equal(await page.getByRole('main').getByRole('heading', { level: 2 }).textContent(), 'Dark mode');
  await column('To do').locator('.card', { hasText: 'Add tokens' }).waitFor();
  assert.equal(await column('To do').locator('.count').textContent(), '1');
});

test('a phase moves between columns by drag and by the status field', async () => {
  const { project, feature } = await openBoard([{ name: 'Schema' }]);

  await card('Schema').dragTo(column('In progress'));
  await column('In progress').locator('.card', { hasText: 'Schema' }).waitFor();
  assert.doesNotMatch(await page.getByRole('main').innerText(), /\bfalse\b/); // a falsy child once rendered as text

  await card('Schema').click();
  await page.getByLabel('Status').selectOption('blocked');
  await page.getByRole('button', { name: 'Save' }).click();
  await column('Blocked').locator('.card', { hasText: 'Schema' }).waitFor();

  await card('Schema').click();
  await page.getByLabel('Status').selectOption('done');
  await page.getByRole('button', { name: 'Save' }).click();
  await column('Done').locator('.card', { hasText: 'Schema' }).waitFor();

  const saved = await (await fetch(`${local}/api/projects/${project.id}/features/${feature.id}`)).json();
  assert.equal(saved.phases[0].status, 'done');
});

test('a new feature path follows its name until edited', async () => {
  await openBoard();
  await page.getByRole('main').getByRole('button', { name: 'New feature' }).click();
  const path = page.getByLabel('Path', { exact: true });
  await page.getByLabel('Name', { exact: true }).fill('New item: Ünicode & a very long tail');
  assert.equal(await path.inputValue(), '/repo-new-item-unicode-a-very-long-tail');
  await path.fill('/custom');
  await page.getByLabel('Name', { exact: true }).fill('Other');
  assert.equal(await path.inputValue(), '/custom');

  await page.getByRole('button', { name: 'Save' }).click(); // blocked: description is required
  assert.ok(await page.locator('#dialog').isVisible());
});

test('invalid metadata keeps the form open with an error', async () => {
  await openBoard();
  await page.getByRole('button', { name: 'Edit project' }).click();
  await fill({ Metadata: '{oops' });

  assert.equal(await page.locator('#form-error').textContent(), 'metadata is not valid JSON');
  assert.ok(await page.locator('#dialog').isVisible());
});

test('a phase is deleted after confirming', async () => {
  await openBoard([{ name: 'Keep' }, { name: 'Drop' }]);
  page.once('dialog', dialog => dialog.accept());
  await card('Drop').click();
  await page.getByRole('button', { name: 'Delete' }).click();

  await card('Drop').waitFor({ state: 'detached' });
  assert.equal(await column('To do').locator('.count').textContent(), '1');
});

test('a phase an agent adds shows up on refresh', async () => {
  const { project, feature } = await openBoard();
  await page.getByText('No phases yet.').waitFor();
  await api('POST', `/api/projects/${project.id}/features/${feature.id}/phases`, { name: 'From agent', status: 'inprogress' });
  await page.evaluate(() => dispatchEvent(new Event('focus')));

  await column('In progress').locator('.card', { hasText: 'From agent' }).waitFor();
});

test('an API change shows up without waiting for the poll', async () => {
  await page.addInitScript(() => { window.setInterval = () => 0; }); // no poll, so only the pushed event can move the card
  const { project, feature } = await openBoard([{ name: 'Remote' }]);
  await card('Remote').waitFor();
  const [phase] = await api('GET', `/api/projects/${project.id}/features/${feature.id}/phases`);
  await api('PATCH', `/api/projects/${project.id}/features/${feature.id}/phases/${phase.id}`, { status: 'done' });
  await column('Done').locator('.card', { hasText: 'Remote' }).waitFor({ timeout: 5000 });
});

test('an API change reaches a tab that gets it relayed from another tab', async () => {
  await context.addInitScript(() => { window.setInterval = () => 0; });
  const leader = await context.newPage(); // takes the lock, so the board below listens on the channel only
  await leader.goto(DEV_SERVER_URL);
  await leader.waitForFunction(() => navigator.locks.query().then(q => q.held.length > 0));
  const { project, feature } = await openBoard([{ name: 'Relayed' }]);
  await card('Relayed').waitFor();
  const [phase] = await api('GET', `/api/projects/${project.id}/features/${feature.id}/phases`);
  await api('PATCH', `/api/projects/${project.id}/features/${feature.id}/phases/${phase.id}`, { status: 'done' });
  await column('Done').locator('.card', { hasText: 'Relayed' }).waitFor({ timeout: 5000 });
});
