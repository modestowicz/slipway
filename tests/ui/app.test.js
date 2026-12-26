// UI tests: the debug app (built by `npm run test:ui`) driven over WebDriver through tauri-driver. Linux only.
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { spawn, execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, rmSync, utimesSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';

const APP = join(process.env.CARGO_TARGET_DIR ?? join(import.meta.dirname, '../../target'), 'debug/slipway-app');
const DRIVER = 'http://127.0.0.1:4444';

const repos = mkdtempSync(join(tmpdir(), 'slipway-repos-'));
const configHome = mkdtempSync(join(tmpdir(), 'slipway-config-'));

function write(rel, content) {
  const path = join(repos, rel);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
}

// For the fixture and for the app, which creates projects and features with git.
const env = {
  ...process.env,
  GIT_CONFIG_GLOBAL: '/dev/null',
  GIT_CONFIG_NOSYSTEM: '1',
  GIT_AUTHOR_NAME: 'Test',
  GIT_AUTHOR_EMAIL: 'test@example.com',
  GIT_COMMITTER_NAME: 'Test',
  GIT_COMMITTER_EMAIL: 'test@example.com',
};

function git(...args) {
  return execFileSync('git', args, { cwd: repos, stdio: 'pipe', env, encoding: 'utf8' });
}

function project(name, description) {
  git('init', '-q', '-b', 'main', name);
  write(`${name}/backlog/meta.md`, description);
  git('-C', name, 'commit', '-q', '--allow-empty', '-m', `Initialize ${name}`);
}

function feature(projectName, name, description) {
  git('-C', projectName, 'worktree', 'add', '-q', '-b', name, `../${projectName}-${name}`, 'main');
  write(`${projectName}-${name}/backlog/${name}/meta.md`, description);
}

const phase = (status, title, body = '') => `${status ? `---\nstatus: ${status}\n---\n` : ''}# ${title}\n\n${body}`;

// Example: open features "new-feature" (valid and invalid phases) and "broken" (empty meta.md), merged "old-feature".
// Other: a second project with no features.
project('Example', 'Example project');
feature('Example', 'new-feature', 'New feature plan');
write('Example-new-feature/backlog/new-feature/10-schema.md', phase('done', 'Schema', 'Tables'));
write('Example-new-feature/backlog/new-feature/20-backend.md', phase('inprogress', 'Backend', 'Handlers\nand more'));
write('Example-new-feature/backlog/new-feature/30-ui.md', phase(null, 'UI'));
write('Example-new-feature/backlog/new-feature/40-bad.md', phase('weird', 'Bad'));
feature('Example', 'broken', '');
// Oldest first: new-feature's worktree is older, whatever the clock resolution.
utimesSync(join(repos, 'Example/.git/worktrees/Example-new-feature/commondir'), 1, 1);
write('Example/backlog/old-feature/meta.md', 'Old feature');
write('Example/backlog/old-feature/20-second.md', phase('todo', 'Second'));
write('Example/backlog/old-feature/10-first.md', phase('done', 'First', 'First step'));
project('Other', '');
mkdirSync(join(repos, 'not-a-project'));

let driver;
let session;

async function wd(method, path, body) {
  const res = await fetch(`${DRIVER}${path}`, { method, headers: { 'Content-Type': 'application/json' }, body: body && JSON.stringify(body) });
  const data = await res.json();
  if (!res.ok) throw new Error(`${method} ${path}: ${JSON.stringify(data.value)}`);
  return data.value;
}

const run = (script, ...args) => wd('POST', `/session/${session}/execute/sync`, { script, args });

async function until(script, ...args) {
  let last;
  for (let i = 0; i < 100; i++) {
    last = await run(script, ...args).catch(err => err.message);
    if (last && !(typeof last === 'string' && last.startsWith('POST'))) return last;
    await new Promise(r => setTimeout(r, 100));
  }
  throw new Error(`timed out: ${script} (last: ${JSON.stringify(last)})`);
}

const navigate = hash => run('location.hash = arguments[0]', hash);
// The reload ends the script's page, so it runs after the script returns.
const reload = () => run('setTimeout(() => location.reload())');

// Column status to card names, in order.
const board = () => run(`return Object.fromEntries([...document.querySelectorAll('.column')].map(c =>
  [c.classList[1], [...c.querySelectorAll('.card strong')].map(s => s.firstChild.textContent)]))`);

before(async () => {
  // The app inherits the driver's environment, so its config dir is the temp one.
  // Saved window state, restored at launch by the window-state plugin.
  mkdirSync(join(configHome, 'com.modestowicz.slipway'), { recursive: true });
  writeFileSync(join(configHome, 'com.modestowicz.slipway/.window-state.json'),
    JSON.stringify({ main: { width: 1100, height: 700, x: 40, y: 30, prev_x: 40, prev_y: 30, maximized: false, visible: true, decorated: false, fullscreen: false } }));
  // No relay or address lookup for the phone endpoint: the tests do not depend on network.
  driver = spawn('tauri-driver', ['--port', '4444'], { env: { ...env, XDG_CONFIG_HOME: configHome, SLIPWAY_RELAY: 'disabled' }, stdio: 'ignore' });
  for (let i = 0; ; i++) {
    try {
      await wd('GET', '/status');
      break;
    } catch (err) {
      if (i > 50) throw err;
      await new Promise(r => setTimeout(r, 100));
    }
  }
  session = (await wd('POST', '/session', { capabilities: { alwaysMatch: { 'tauri:options': { application: APP } } } })).sessionId;
});

after(async () => {
  if (session) await wd('DELETE', `/session/${session}`).catch(() => {});
  driver?.kill();
});

test('the window opens at its saved size and position', async () => {
  const { x, y, width, height } = await wd('GET', `/session/${session}/window/rect`);
  assert.deepEqual({ x, y, width, height }, { x: 40, y: 30, width: 1100, height: 700 });
  await wd('POST', `/session/${session}/window/rect`, { width: 1200, height: 800 });
});

test('without a repos folder, shows the folder picker screen', async () => {
  const text = await until(`return document.querySelector('.empty button')?.textContent`);
  assert.equal(text, 'Choose repos folder');
  assert.equal(await run(`return document.getElementById('preferences').hidden`), false);
});

// Maximize and minimize need a window manager, which the test display may not have; close would end the session.
test('the top rows are the title bar: no decorations, window buttons, drag regions', async () => {
  assert.equal(await run('return window.__TAURI__.window.getCurrentWindow().isDecorated()'), false);
  assert.deepEqual(await run(`return [...document.querySelectorAll('.window-controls button')].map(b => [b.getAttribute('aria-label'), b.offsetWidth > 0])`),
    [['Minimize', true], ['Maximize', true], ['Close', true]]);
  assert.deepEqual(await run(`return ['.sidebar-top', '.main-bar'].map(s => document.querySelector(s).dataset.tauriDragRegion)`), ['deep', 'deep']);
});

test('in a narrow window, the window buttons and the sidebar stay in view when the page scrolls', async () => {
  await wd('POST', `/session/${session}/window/rect`, { width: 700, height: 600 });
  try {
    await until('return innerWidth <= 760');
    assert.deepEqual(await run(`document.getElementById('content').style.height = '3000px'; scrollTo(0, 500);
      return [document.querySelector('.window-controls'), document.getElementById('sidebar')].map(el => el.getBoundingClientRect().top)`), [12, 0]);
  } finally {
    await run(`document.getElementById('content').style.height = ''; scrollTo(0, 0)`);
    await wd('POST', `/session/${session}/window/rect`, { width: 1200, height: 800 });
  }
});

test('with a repos folder, shows the first project and its first feature', async () => {
  mkdirSync(join(configHome, 'com.modestowicz.slipway'), { recursive: true });
  writeFileSync(join(configHome, 'com.modestowicz.slipway/config.json'), JSON.stringify({ repo_dir: repos }));
  await reload();
  await until(`return document.querySelector('.main-bar h2')?.firstChild.textContent === 'New feature'`);
  assert.equal(await run('return location.hash'), '#/projects/Example/features/new-feature');
  assert.deepEqual(await run(`return [...document.querySelectorAll('#project-select option')].map(o => o.value)`), ['Example', 'Other']);
  assert.deepEqual(await run(`return [...document.querySelectorAll('.features strong')].map(s => s.firstChild.textContent)`), ['New feature', 'Broken']);
  // Broken has an empty meta.md, New feature an invalid phase.
  assert.deepEqual(await run(`return [...document.querySelectorAll('.features .dot')].map(d => d.getAttribute('aria-label'))`), ['Blocked', 'Blocked']);
});

test('the logo is in the sidebar\'s top row, and the window buttons at the right end of the main bar', async () => {
  const [logo, row, buttons, bar] = await run(`return [document.querySelector('.brand img'), document.querySelector('.sidebar-top'),
    document.querySelector('.window-controls'), document.querySelector('.main-bar')].map(el => el.getBoundingClientRect().toJSON())`);
  assert.equal(await run(`return document.querySelector('.brand').parentElement.className`), 'sidebar-top');
  assert.ok(logo.height >= 24, `height ${logo.height}`);
  assert.ok(logo.top >= row.top && logo.bottom <= row.bottom, `logo ${logo.top}-${logo.bottom}, row ${row.top}-${row.bottom}`);
  assert.ok(bar.right - buttons.right <= 12, `buttons end ${buttons.right}, bar ${bar.right}`);
});

test('the project picker is on one line in the sidebar, and the title on one line with the window buttons', async () => {
  const centers = selectors => run(`return arguments[0].map(s => { const r = document.querySelector(s).getBoundingClientRect(); return r.top + r.height / 2; })`, selectors);
  assert.equal(await run(`return ['#project-select', '#new-project'].every(s => document.querySelector('#sidebar ' + s))`), true);
  for (const line of [await centers(['#project-select', '#new-project']), await centers(['.main-bar h2', '.window-controls'])]) {
    assert.ok(Math.abs(line[0] - line[1]) < 2, `centers ${line}`);
  }
});

test('an invalid feature shows an error icon with the error', async () => {
  const title = await run(`return document.querySelector('.features li .error-icon')?.title`);
  assert.match(title, /meta\.md/);
  assert.equal(await run(`return document.querySelectorAll('.features li')[0].querySelector('.error-icon')`), null);
});

test('board puts phases in their status columns and invalid ones in Blocked', async () => {
  await navigate('#/projects/Example/features/new-feature');
  await until(`return document.querySelector('.main-bar h2')?.firstChild.textContent === 'New feature'`);
  assert.deepEqual(await board(), { todo: ['UI'], inprogress: ['Backend'], blocked: ['Bad'], done: ['Schema'] });
  assert.match(await run(`return document.querySelector('.column.blocked .error-icon').title`), /weird/);
  assert.equal(await run(`return document.querySelectorAll('.column:not(.blocked) .error-icon').length`), 0);
  assert.equal(await run(`return document.querySelector('.column.inprogress .card p').innerHTML`), 'Handlers<br>and more');
  assert.equal(await run(`return document.querySelector('.feature-head p').textContent`), 'New feature plan');
});

test('a card opens its details in place of the columns, and the chevron closes them', async () => {
  // Column left and right edges relative to the view, once the animation is over.
  const columns = async () => {
    await new Promise(r => setTimeout(r, 500));
    return run(`const view = document.querySelector('.board-view').getBoundingClientRect();
      return [view.width, Object.fromEntries([...document.querySelectorAll('.column')].map(c => {
        const r = c.getBoundingClientRect();
        return [c.classList[1], [Math.round(r.left - view.left), Math.round(r.right - view.left)]];
      }))]`);
  };
  const [, before] = await columns();
  await run(`document.querySelector('.column.inprogress .card').click()`);
  await until(`return document.querySelector('.board-view.open .detail h3')?.firstChild.textContent === 'Backend'`);
  assert.equal(await run(`return document.querySelector('.detail .description').innerHTML`), '<p>Handlers<br>and more</p>');
  assert.equal(await run(`return document.querySelector('.detail .status').textContent`), 'In progress');
  assert.equal(await run(`return document.activeElement.className`), 'back');
  // The panel grew over its own column and pushed the column on its left out left, the ones on its right out right.
  const [width, open] = await columns();
  assert.ok(open.todo[1] <= 0, `todo at ${open.todo}`);
  assert.deepEqual(open.inprogress, before.inprogress);
  assert.ok(open.blocked[0] >= width && open.done[0] >= width, `blocked at ${open.blocked}, done at ${open.done}`);
  assert.equal(await run(`return getComputedStyle(document.querySelector('.phase-detail')).clipPath`), 'inset(0px round 14px)');
  // A column taller than the panel's content: the panel still fills the board's height.
  assert.deepEqual(await run(`document.querySelector('.column.done').style.height = '700px';
    return [document.querySelector('.detail').offsetHeight, document.querySelector('.board').offsetHeight]`), [700, 700]);
  await run(`document.querySelector('.column.done').style.height = ''`);
  await run(`document.querySelector('.back').click()`);
  assert.deepEqual((await columns())[1], before);
  assert.equal(await run(`return getComputedStyle(document.querySelector('.phase-detail')).visibility`), 'hidden');
  assert.equal(await run(`return document.activeElement.dataset.file`), '20-backend.md');
});

test('a closed panel leaves no space, and an invalid phase shows the Blocked status', async () => {
  await run(`document.querySelector('.column.blocked .card').click()`);
  await until(`return document.querySelector('.board-view.open .detail h3')?.firstChild.textContent === 'Bad'`);
  assert.equal(await run(`return document.querySelector('.detail .status').textContent`), 'Blocked');
  await run(`document.querySelector('.detail').style.minHeight = '1500px'; document.querySelector('.back').click()`);
  await new Promise(r => setTimeout(r, 500));
  // The board stretches with the shared grid row, so compare with its tallest column.
  const [view, tallest] = await run(`return [document.querySelector('.board-view').offsetHeight,
    Math.max(...[...document.querySelectorAll('.column')].map(c => c.offsetHeight))]`);
  assert.equal(view, tallest);
});

test('Space on a card opens it, and selecting a card text does not', async () => {
  await run(`document.querySelector('.column.inprogress .card').focus()`);
  await type(' ');
  await new Promise(r => setTimeout(r, 500));
  assert.equal(await run(`return !!document.querySelector('.board-view.open')`), true);
  await run(`document.querySelector('.back').click()`);
  await run(`const card = document.querySelector('.column.inprogress .card');
    getSelection().selectAllChildren(card.querySelector('.file'));
    card.click()`);
  assert.equal(await run(`return !!document.querySelector('.board-view.open')`), false);
  await run(`getSelection().removeAllRanges()`);
});

test('a phase whose file goes closes, and stays closed when the file comes back', async () => {
  const file = join(repos, 'Example-new-feature/backlog/new-feature/20-backend.md');
  const content = readFileSync(file, 'utf8');
  await run(`document.querySelector('.column.inprogress .card').click()`);
  await until(`return document.querySelector('.board-view.open')`);
  rmSync(file);
  await until(`return !document.querySelector('.board-view.open') && document.querySelectorAll('.column.inprogress .card').length === 0`);
  writeFileSync(file, content);
  await until(`return document.querySelectorAll('.column.inprogress .card').length === 1`);
  assert.equal(await run(`return !!document.querySelector('.board-view.open')`), false);
});

test('a reload shows a hand-edited phase file', async () => {
  write('Example-new-feature/backlog/new-feature/30-ui.md', phase('done', 'UI'));
  await reload();
  await until(`return document.querySelectorAll('.column.done .card').length === 2`);
  assert.deepEqual(await board(), { todo: [], inprogress: ['Backend'], blocked: ['Bad'], done: ['Schema', 'UI'] });
});

test('an edit in a worktree shows on the open board without a reload', async () => {
  await run('window.notReloaded = true');
  write('Example-new-feature/backlog/new-feature/25-api.md', phase('inprogress', 'API'));
  await until(`return document.querySelectorAll('.column.inprogress .card').length === 2`);
  assert.deepEqual(await board(), { todo: [], inprogress: ['Backend', 'API'], blocked: ['Bad'], done: ['Schema', 'UI'] });
  assert.equal(await run('return window.notReloaded'), true);
});

test('descriptions render as markdown with raw HTML as text, and cards show their first 3 lines', async () => {
  const body = '## Plan\n\n- one `code span`\n- two\n\n<img src=x onerror="window.ran = true">\n\n![pixel](https://example.com/p.png)\n\nMore\n\n[link](javascript:window.ran=true)';
  write('Example-new-feature/backlog/new-feature/10-schema.md', phase('done', 'Schema', body));
  await until(`return document.querySelector('.column.done .card h2')`);
  const [code, height, scrollHeight, lineHeight] = await run(`const m = document.querySelector('.column.done .card .markdown');
    return [m.querySelector('code').textContent, m.offsetHeight, m.scrollHeight, parseFloat(getComputedStyle(m).lineHeight)]`);
  assert.equal(code, 'code span');
  assert.ok(height <= 3 * lineHeight + 1 && scrollHeight > height, `height ${height}, scroll ${scrollHeight}, line ${lineHeight}`);
  await run(`document.querySelector('.column.done .card').click()`);
  await until(`return document.querySelector('.board-view.open .detail h3')?.firstChild.textContent === 'Schema'`);
  assert.deepEqual(await run(`const d = document.querySelector('.detail .description');
    return [d.querySelector('h2').textContent, d.querySelectorAll('li').length, !!d.querySelector('img'), d.textContent.includes('<img src=x'), window.ran ?? null, d.querySelector('a').title, d.querySelector('a').hasAttribute('href')]`),
    ['Plan', 2, false, true, null, 'javascript:window.ran=true', false]);
  const href = await run('return location.href');
  await run(`document.querySelector('.detail .description a').click()`);
  assert.equal(await run('return location.href'), href);
  assert.equal(await run('return window.ran ?? null'), null);
  await run(`document.querySelector('.back').click()`);
});

test('a card whose description starts with a code block shows its first 3 lines', async () => {
  write('Example-new-feature/backlog/new-feature/10-schema.md', phase('done', 'Schema', '```\n1\n2\n3\n4\n5\n6\n```'));
  await until(`return document.querySelector('.column.done .card pre')`);
  const [height, lineHeight] = await run(`const m = document.querySelector('.column.done .card .markdown');
    return [m.offsetHeight, parseFloat(getComputedStyle(m.querySelector('code')).lineHeight)]`);
  assert.ok(height <= 3 * lineHeight + 1, `height ${height}, line ${lineHeight}`);
});

const readConfig = () => JSON.parse(readFileSync(join(configHome, 'com.modestowicz.slipway/config.json'), 'utf8'));
// Waits for the view the app saves in the background.
async function untilConfig(check) {
  for (let i = 0; i < 100; i++) {
    if (check(readConfig())) return;
    await new Promise(r => setTimeout(r, 100));
  }
  assert.fail(`config.json never matched: ${JSON.stringify(readConfig())}`);
}
const featureShown = title => until(`return document.querySelector('.main-bar h2')?.firstChild.textContent === arguments[0]`, title);

test('a project opens on its last shown feature', async () => {
  await navigate('#/projects/Example/features/new-feature');
  await featureShown('New feature');
  await navigate('#/projects/Example/features/broken');
  await featureShown('Broken');
  await navigate('#/projects/Example');
  await until(`return location.hash === '#/projects/Example/features/broken'`);
  await untilConfig(c => c.views?.Example?.feature === 'broken');
});

test('a feature reopens its open phase when it gets focus again, and not once closed', async () => {
  await navigate('#/projects/Example/features/new-feature');
  await featureShown('New feature');
  await run(`document.querySelector('.column.inprogress .card').click()`);
  await until(`return document.querySelector('.board-view.open .detail h3')?.firstChild.textContent === 'Backend'`);
  await navigate('#/projects/Example/features/broken');
  await featureShown('Broken');
  await untilConfig(c => c.views?.Example?.phases?.['new-feature'] === '20-backend.md');
  await navigate('#/projects/Example/features/new-feature');
  await until(`return document.querySelector('.board-view.open .detail h3')?.firstChild.textContent === 'Backend'`);
  await run(`document.querySelector('.back').click()`);
  await until(`return !document.querySelector('.board-view.open')`);
  await navigate('#/projects/Example/features/broken');
  await featureShown('Broken');
  await untilConfig(c => c.views?.Example?.phases === undefined);
  await navigate('#/projects/Example/features/new-feature');
  await featureShown('New feature');
  assert.equal(await run(`return document.querySelector('.board-view.open')`), null);
});

const descriptionToggle = () => run(`const b = document.querySelector('.description-toggle');
  return b.hidden ? null : [b.textContent, b.getAttribute('aria-expanded')]`);

test('a short feature description shows no toggle', async () => {
  await navigate('#/projects/Example/features/new-feature');
  await featureShown('New feature');
  await until(`return document.querySelector('.feature-description')?.isConnected`);
  assert.equal(await descriptionToggle(), null);
});

test('a long feature description shows 4 lines, and its expanded state is kept and saved', async () => {
  const lines = Array.from({ length: 10 }, (_, i) => `Line ${i + 1}`).join('\n');
  write('Example-new-feature/backlog/new-feature/meta.md', lines);
  await until(`return document.querySelector('.feature-description')?.textContent.includes('Line 10')`);
  await until(`return !document.querySelector('.description-toggle').hidden`);
  const [height, lineHeight] = await run(`const m = document.querySelector('.feature-description');
    return [m.offsetHeight, parseFloat(getComputedStyle(m.querySelector('p')).lineHeight)]`);
  assert.ok(height <= 4 * lineHeight + 1, `height ${height}, line ${lineHeight}`);
  assert.deepEqual(await descriptionToggle(), ['Show more', 'false']);
  await run(`document.querySelector('.description-toggle').click()`);
  assert.deepEqual(await descriptionToggle(), ['Show less', 'true']);
  assert.equal(await run(`const m = document.querySelector('.feature-description'); return m.scrollHeight <= m.clientHeight + 1 && !m.classList.contains('collapsed')`), true);
  // A change re-renders the board.
  write('Example-new-feature/backlog/new-feature/30-ui.md', phase(null, 'UI', 'Changed'));
  await until(`return [...document.querySelectorAll('.card')].some(c => c.textContent.includes('Changed'))`);
  assert.deepEqual(await descriptionToggle(), ['Show less', 'true']);
  await navigate('#/projects/Example/features/broken');
  await featureShown('Broken');
  await navigate('#/projects/Example/features/new-feature');
  await featureShown('New feature');
  assert.deepEqual(await descriptionToggle(), ['Show less', 'true']);
  await untilConfig(c => c.views?.Example?.expanded?.includes('new-feature'));
  await run(`document.querySelector('.description-toggle').click()`);
  assert.deepEqual(await descriptionToggle(), ['Show more', 'false']);
  await untilConfig(c => c.views?.Example?.expanded === undefined);
});

test('a feature description that starts with a code block or a heading shows 4 lines', async () => {
  write('Example-new-feature/backlog/new-feature/meta.md', '```\n1\n2\n3\n4\n5\n6\n```');
  await until(`return document.querySelector('.feature-description pre')`);
  // The pre's own padding and border show too.
  const [height, lineHeight, box] = await run(`const m = document.querySelector('.feature-description'), s = getComputedStyle(m.querySelector('pre'));
    return [m.offsetHeight, parseFloat(getComputedStyle(m.querySelector('code')).lineHeight),
      ['paddingTop', 'paddingBottom', 'borderTopWidth', 'borderBottomWidth'].reduce((sum, k) => sum + parseFloat(s[k]), 0)]`);
  assert.ok(height < 5 * lineHeight + box, `height ${height}, line ${lineHeight}, box ${box}`);
  write('Example-new-feature/backlog/new-feature/meta.md', '## Plan\n\n1\n2\n3\n4\n5\n6');
  await until(`return document.querySelector('.feature-description h2')`);
  const [height2, headLine, line] = await run(`const m = document.querySelector('.feature-description');
    return [m.offsetHeight, parseFloat(getComputedStyle(m.querySelector('h2')).lineHeight), parseFloat(getComputedStyle(m.querySelector('p')).lineHeight)]`);
  assert.ok(height2 < headLine + 4 * line, `height ${height2}, heading ${headLine}, line ${line}`);
  await until(`return !document.querySelector('.description-toggle').hidden`);
  write('Example-new-feature/backlog/new-feature/meta.md', Array.from({ length: 10 }, (_, i) => `Line ${i + 1}`).join('\n'));
  await until(`return document.querySelector('.feature-description')?.textContent.includes('Line 10')`);
});

test('a feature saved as expanded opens expanded after a restart', async () => {
  const config = readConfig();
  config.views.Example.expanded = ['new-feature'];
  writeFileSync(join(configHome, 'com.modestowicz.slipway/config.json'), JSON.stringify(config));
  await reload();
  // The app restarts on the last shown feature, new-feature.
  await until(`return document.querySelector('.description-toggle')?.textContent === 'Show less'`);
  await run(`document.querySelector('.description-toggle').click()`);
  await untilConfig(c => c.views?.Example?.expanded === undefined);
  write('Example-new-feature/backlog/new-feature/meta.md', 'New feature plan');
  write('Example-new-feature/backlog/new-feature/30-ui.md', phase(null, 'UI'));
  await until(`return document.querySelector('.feature-description')?.textContent === 'New feature plan'`);
});

test('the app starts on the last shown project', async () => {
  await navigate('#/projects/Other');
  await until(`return document.getElementById('project-select').value === 'Other'`);
  // A start: the page without a hash.
  await run(`history.replaceState(null, '', location.pathname)`);
  await reload();
  await until(`return location.hash === '#/projects/Other' && document.getElementById('project-select').value === 'Other'`);
  await untilConfig(c => c.last_project === 'Other');
  await navigate('#/projects/Example/features/new-feature');
  await featureShown('New feature');
});

const sidebarTab = name => run(`[...document.querySelectorAll('.sidebar-tabs a')].find(a => a.textContent === arguments[0]).click()`, name);
const sidebarFeatures = () => run(`return [...document.querySelectorAll('.features strong')].map(s => s.firstChild.textContent)`);

test('the Archive sidebar tab lists merged features and shows one in a read-only Done column', async () => {
  await sidebarTab('Archive');
  await until(`return location.hash === '#/projects/Example/archive/old-feature' && document.querySelector('.board-view.single')`);
  assert.deepEqual(await sidebarFeatures(), ['Old feature']);
  assert.equal(await run(`return document.querySelector('.features small').textContent`), '2 phases');
  // Second is `todo` in its file: a merged feature's phases are all Done.
  assert.deepEqual(await board(), { done: ['First', 'Second'] });
  assert.equal(await run(`return document.querySelector('.main-bar h2').firstChild.textContent`), 'Old feature');
  assert.deepEqual(await run(`return ['edit-description', 'merge-feature', 'new-feature', 'show-terminal'].filter(id => document.getElementById(id))`), []);
  assert.equal(await run(`return document.getElementById('sidebar').hidden`), false);
});

test('an archived phase opens its details with status Done', async () => {
  await run(`document.querySelector('.card').click()`);
  await until(`return document.querySelector('.board-view.open .detail h3')?.firstChild.textContent === 'First'`);
  assert.equal(await run(`return document.querySelector('.detail .status').textContent`), 'Done');
  await run(`document.querySelector('.back').click()`);
  await until(`return !document.querySelector('.board-view.open')`);
});

test('in a wide window, the description, the archive board and the phase details fill the main area', async () => {
  // Right edge of an element, and of its parent's content box.
  const edges = sel => run(`const el = document.querySelector(arguments[0]), box = el.closest(arguments[1]);
    return [Math.round(el.getBoundingClientRect().right), Math.round(box.getBoundingClientRect().right - parseFloat(getComputedStyle(box).paddingRight) - parseFloat(getComputedStyle(box).borderRightWidth))]`, ...sel);
  await wd('POST', `/session/${session}/window/rect`, { width: 1600, height: 900 });
  try {
    await until('return innerWidth >= 1500');
    for (const sel of ['.feature-head .markdown', '.board-view']) {
      const [right, content] = await edges([sel, '#content']);
      assert.equal(right, content, sel);
    }
    await run(`document.querySelector('.card').click()`);
    await until(`return document.querySelector('.board-view.open .detail .description')`);
    const [right, detail] = await edges(['.detail .description', '.detail']);
    assert.equal(right, detail);
  } finally {
    await run(`document.querySelector('.board-view.open .back')?.click()`);
    await wd('POST', `/session/${session}/window/rect`, { width: 1200, height: 800 });
  }
  await until(`return !document.querySelector('.board-view.open') && innerWidth < 1500`);
});

test('an unknown archived feature falls back to the first one, and Backlog goes back to the open features', async () => {
  await navigate('#/projects/Example/archive/missing');
  await until(`return location.hash === '#/projects/Example/archive/old-feature'`);
  await sidebarTab('Backlog');
  await until(`return location.hash.startsWith('#/projects/Example/features/') && document.getElementById('new-feature')`);
  assert.ok((await sidebarFeatures()).includes('New feature'));
  assert.equal(await run(`return document.querySelectorAll('.column').length`), 4);
});

test('a project without features shows an empty board', async () => {
  await navigate('#/projects/Other');
  await until(`return document.querySelector('main .empty')?.textContent === 'No open features in this project.'`);
  assert.equal(await run(`return document.getElementById('project-select').value`), 'Other');
});

test('an unknown project in the hash falls back to the last shown project', async () => {
  await navigate('#/projects/Other');
  await until(`return document.getElementById('project-select').value === 'Other'`);
  await navigate('#/projects/Missing/archive');
  await until(`return location.hash === '#/projects/Other/archive'`);
  await navigate('#/projects/Example/archive');
  await until(`return location.hash === '#/projects/Example/archive/old-feature'`);
  await navigate('#/projects/Missing/archive');
  await until(`return location.hash === '#/projects/Example/archive/old-feature'`);
});

test('a repos folder that is gone still offers the Repos folder button in Preferences', async () => {
  writeFileSync(join(configHome, 'com.modestowicz.slipway/config.json'), JSON.stringify({ repo_dir: join(repos, 'gone') }));
  await reload();
  await until(`return !document.getElementById('error').hidden`);
  await run(`document.getElementById('preferences').click()`);
  await until(`return document.getElementById('create').open`);
  assert.equal(await run(`return document.querySelector('#create .repo-row .path').textContent`), join(repos, 'gone'));
  assert.equal(await run(`return document.getElementById('repo-dir').textContent`), 'Change');
  await run(`document.getElementById('create').close()`);
});

test('a feature name from an unknown project is not looked up in the fallback project', async () => {
  writeFileSync(join(configHome, 'com.modestowicz.slipway/config.json'), JSON.stringify({ repo_dir: repos }));
  await navigate('#/projects/Missing/features/new-feature');
  await until(`return location.hash === '#/projects/Example/features/new-feature'`);
});

// Fills the open create form and submits it.
const submitCreate = (name, description) => run(`const f = document.querySelector('#create form');
  f.name.value = arguments[0];
  f.name.dispatchEvent(new Event('input'));
  f.description.value = arguments[1];
  f.querySelector('button[type=submit]').click()`, name, description);

test('the project form creates a git repo and opens the project', async () => {
  await until(`return location.hash === '#/projects/Example/features/new-feature'`);
  await run(`document.getElementById('new-project').click()`);
  await until(`return document.getElementById('create').open`);
  assert.match(await run(`return document.querySelector('#create .hint').textContent`), /already exists/);
  await submitCreate('Created', 'Created project');
  await until(`return location.hash === '#/projects/Created'`);
  assert.equal(await run(`return document.getElementById('create').open`), false);
  // The project list refreshes after the hash change.
  await until(`return document.getElementById('project-select').value === 'Created'`);
  assert.equal(git('-C', 'Created', 'log', '--format=%s').trim(), 'Initialize Created');
  assert.equal(readFileSync(join(repos, 'Created/backlog/meta.md'), 'utf8'), 'Created project');
  assert.equal(git('-C', 'Created', 'ls-files').trim(), 'backlog/meta.md');
});

const formError = `const e = document.querySelector('#create .form-error'); return !e.hidden && e.textContent`;

test('the project form shows the error and stays open when the project exists', async () => {
  await run(`document.getElementById('new-project').click()`);
  await submitCreate('Example', '');
  assert.match(await until(formError), /project exists/);
  assert.equal(await run(`return document.getElementById('create').open`), true);
  await run(`document.getElementById('create').close()`);
});

test('the project form adds an existing git repo and refuses a plain folder', async () => {
  git('init', '-q', '-b', 'main', 'Existing');
  write('Existing/app.txt', 'app');
  git('-C', 'Existing', 'add', 'app.txt');
  git('-C', 'Existing', 'commit', '-q', '-m', 'App');
  await run(`document.getElementById('new-project').click()`);
  await until(`return document.getElementById('create').open`);
  await submitCreate('Existing', 'Existing project');
  await until(`return location.hash === '#/projects/Existing'`);
  assert.equal(git('-C', 'Existing', 'log', '-1', '--format=%s').trim(), 'Add Slipway backlog');
  assert.deepEqual(git('-C', 'Existing', 'ls-files').trim().split('\n'), ['app.txt', 'backlog/meta.md']);

  write('Plain/notes.txt', 'notes');
  await run(`document.getElementById('new-project').click()`);
  await until(`return document.getElementById('create').open`);
  await submitCreate('Plain', '');
  assert.match(await until(formError), /git init/);
  assert.equal(await run(`return document.getElementById('create').open`), true);
  assert.equal(execFileSync('ls', ['-A', join(repos, 'Plain')], { encoding: 'utf8' }), 'notes.txt\n');
  await run(`document.getElementById('create').close()`);
  // The tests below work in Created.
  await navigate('#/projects/Created');
  await until(`return document.getElementById('project-select').value === 'Created'`);
});

// Opens Import project with the file dialog stubbed to resolve to `file`, then clicks Choose file.
async function importFile(file) {
  await run(`document.getElementById('import-project').click()`);
  await until(`return document.getElementById('create').open && document.querySelector('#create .import')`);
  await run(`window.__TAURI__.dialog.open = () => Promise.resolve(arguments[0]);
    [...document.querySelectorAll('#create button')].find(b => b.textContent === 'Choose file…').click()`, file);
}
const importButton = `return document.querySelector('#create button[type=submit]')`;

test('Import project shows the prompt, previews a valid file, imports it, and lists the errors of an invalid one', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'slipway-import-'));
  const valid = join(dir, 'valid.json');
  writeFileSync(valid, JSON.stringify({ name: 'Imported', description: 'Imported project', features: [
    { name: 'Recipe storage', description: 'Store recipes', phases: [{ name: 'Schema' }, { name: 'API', status: 'done' }] },
    { name: 'Search', description: 'Find recipes' },
  ] }));
  await importFile(valid);
  assert.match(await run(`return document.querySelector('#create .import-prompt').value`), /"\$schema"/);
  await until(`return !document.querySelector('#create .import-preview').hidden`);
  assert.deepEqual(await run(`return [...document.querySelectorAll('#create .import-features li')].map(l => l.textContent)`),
    [`Recipe storage2 phases${join(repos, 'Imported-recipe-storage')}`, `Search0 phases${join(repos, 'Imported-search')}`]);
  await run(`document.querySelector('#create button[type=submit]').click()`);
  await until(`return location.hash.startsWith('#/projects/Imported/')`);
  assert.equal(await run(`return document.getElementById('create').open`), false);
  await until(`return document.querySelectorAll('.features strong').length === 2`);
  assert.deepEqual((await sidebarFeatures()).sort(), ['Recipe storage', 'Search']);
  assert.equal(readFileSync(join(repos, 'Imported-recipe-storage/backlog/recipe-storage/20-api.md'), 'utf8'), '---\nstatus: done\n---\n# API\n');

  const before = execFileSync('ls', ['-A', repos], { encoding: 'utf8' });
  const invalid = join(dir, 'invalid.json');
  writeFileSync(invalid, JSON.stringify({ name: 'Bad', features: [{ name: '!!!', description: '' }], extra: 1 }));
  await importFile(invalid);
  assert.equal(await until(formError), 'extra: unknown key\nfeatures[0].name: needs a Latin letter or digit\nfeatures[0].description: must not be empty');
  assert.equal(await run(importButton + '.disabled'), true);
  assert.equal(await run(`return document.querySelector('#create .import-preview').hidden`), true);
  assert.equal(execFileSync('ls', ['-A', repos], { encoding: 'utf8' }), before);
  await run(`document.getElementById('create').close()`);
  rmSync(dir, { recursive: true });
  await navigate('#/projects/Created');
  await until(`return document.getElementById('project-select').value === 'Created'`);
});

// Types into the create form's name field and returns the shown worktree path.
const typeName = name => run(`const f = document.querySelector('#create form');
  f.name.value = arguments[0];
  f.name.dispatchEvent(new Event('input'));
  return document.querySelector('#create .path').textContent`, name);

test('the feature form derives the worktree from the name and refuses a name without letters or digits', async () => {
  await run(`document.getElementById('new-feature').click()`);
  await until(`return document.getElementById('create').open`);
  assert.equal(await run(`return document.querySelector('#create .hint')`), null);
  assert.equal(await typeName('My new'), join(repos, 'Created-my-new'));
  assert.equal(await typeName('My new Feature!'), join(repos, 'Created-my-new-feature'));
  assert.equal(await typeName('Café crème'), join(repos, 'Created-cafe-creme'));
  assert.equal(await typeName('Zażółć gęślą Straße'), join(repos, 'Created-zazolc-gesla-strasse'));
  assert.equal(await typeName('!!!'), join(repos, 'Created-<name>'));
  await submitCreate('!!!', 'Plan');
  assert.equal(await run(`const e = document.querySelector('#create .form-error'); return !e.hidden && e.textContent`), 'The name needs a Latin letter or digit.');
  assert.equal(await run(`return document.getElementById('create').open`), true);
  await typeName('!!!x');
  assert.equal(await run(`return document.querySelector('#create .form-error').hidden`), true);
  assert.equal(git('-C', 'Created', 'worktree', 'list').trim().split('\n').length, 1);

  // Real key presses: the field stops at 100 characters.
  const input = await wd('POST', `/session/${session}/element`, { using: 'css selector', value: '#create input[name=name]' });
  await run(`document.querySelector('#create input[name=name]').value = ''`);
  await wd('POST', `/session/${session}/element/${Object.values(input)[0]}/value`, { text: 'a'.repeat(101) });
  assert.equal(await run(`return document.querySelector('#create input[name=name]').value.length`), 100);

  await submitCreate('My new\tFeature! ', 'Plan');
  await until(`return document.querySelector('.main-bar h2')?.firstChild.textContent === 'My new Feature!'`);
  assert.equal(await run('return location.hash'), '#/projects/Created/features/my-new-feature');
  assert.deepEqual(await sidebarFeatures(), ['My new Feature!']);
  assert.equal(readFileSync(join(repos, 'Created-my-new-feature/backlog/my-new-feature/meta.md'), 'utf8'), '# My new Feature!\n\nPlan');
});

test('the feature form shows the worktree path and creates a worktree on the board', async () => {
  await run(`document.getElementById('new-feature').click()`);
  await until(`return document.getElementById('create').open`);
  assert.equal(await typeName('First'), join(repos, 'Created-first'));
  await submitCreate('First', 'First plan');
  await until(`return document.querySelector('.main-bar h2')?.firstChild.textContent === 'First'`);
  assert.equal(await run('return location.hash'), '#/projects/Created/features/first');
  assert.equal(await run(`return document.querySelector('.feature-head p').textContent`), 'First plan');
  assert.deepEqual(await sidebarFeatures(), ['My new Feature!', 'First']);
  assert.ok(existsSync(join(repos, 'Created-first/.git')));
  assert.equal(git('-C', 'Created-first', 'branch', '--show-current').trim(), 'first');
});

test('Edit description rewrites the feature meta.md', async () => {
  await run(`document.getElementById('edit-description').click()`);
  await until(`return document.getElementById('create').open`);
  assert.equal(await run(`return document.querySelector('#create textarea').value`), 'First plan');
  await run(`const f = document.querySelector('#create form'); f.description.value = 'Second plan'; f.querySelector('button[type=submit]').click()`);
  await until(`return document.querySelector('.feature-head p').textContent === 'Second plan'`);
  assert.equal(await run(`return document.getElementById('create').open`), false);
  assert.equal(readFileSync(join(repos, 'Created-first/backlog/first/meta.md'), 'utf8'), '# First\n\nSecond plan');
});

test('Preferences restores the agent workflow in the open features of the project and commits it', async () => {
  await navigate('#/projects/Created/features/first');
  await until(`return document.querySelector('.main-bar h2')?.firstChild.textContent === 'First'`);
  const edited = '<!-- slipway -->\nEdited\n<!-- /slipway -->\n';
  write('Created-first/AGENTS.md', edited);
  // An existing CLAUDE.md with an old block gets the import in place of the block.
  write('Created-first/CLAUDE.md', `# Rules\n${edited}`);
  // An agent file from an older Slipway is left alone.
  write('Created-first/.claude/agents/slipway-reviewer.md', 'Edited\n');
  write('Created-my-new-feature/AGENTS.md', edited);
  write('Example-new-feature/AGENTS.md', edited);
  const features = ['Created-first', 'Created-my-new-feature'];
  // Committed, so the restore does not skip them as uncommitted changes.
  for (const w of features) {
    git('-C', w, 'add', '-A');
    git('-C', w, 'commit', '-q', '--allow-empty', '-m', 'Edits');
  }
  const heads = Object.fromEntries(['Created', ...features].map(w => [w, git('-C', w, 'rev-parse', 'HEAD').trim()]));
  await run(`document.getElementById('preferences').click()`);
  await until(`return document.getElementById('restore-workflow')`);
  assert.equal(await run(`return document.getElementById('restore-workflow').textContent`), 'Restore agent workflow settings in Created');
  await run(`document.getElementById('restore-workflow').click()`);
  assert.equal(await until(`return document.querySelector('#create [role=status]').textContent`), 'Restored and committed in 2 features');
  assert.equal(await run(`return document.querySelector('#create .form-error').hidden`), true);
  for (const worktree of features) {
    const text = readFileSync(join(repos, worktree, 'AGENTS.md'), 'utf8');
    assert.match(text, /<!-- slipway -->\n## Backlog/, worktree);
    assert.match(text, /<!-- \/slipway -->\n/, worktree);
    assert.doesNotMatch(text, /Edited/, worktree);
    const claude = worktree === 'Created-first';
    assert.equal(git('-C', worktree, 'show', '--name-only', '--format=', 'HEAD').trim(), claude ? 'AGENTS.md\nCLAUDE.md' : 'AGENTS.md', worktree);
    if (claude) assert.equal(readFileSync(join(repos, worktree, 'CLAUDE.md'), 'utf8'), '# Rules\n@AGENTS.md\n');
    else assert.equal(existsSync(join(repos, worktree, 'CLAUDE.md')), false, worktree);
    assert.equal(existsSync(join(repos, worktree, 'GEMINI.md')), false, worktree);
    assert.equal(git('-C', worktree, 'log', '-1', '--format=%s').trim(), 'Restore Slipway agent workflow', worktree);
    assert.equal(git('-C', worktree, 'rev-parse', 'HEAD^').trim(), heads[worktree], worktree);
    assert.equal(git('-C', worktree, 'status', '--porcelain', '--', 'AGENTS.md', 'CLAUDE.md'), '', worktree);
  }
  assert.equal(readFileSync(join(repos, 'Created-first/.claude/agents/slipway-reviewer.md'), 'utf8'), 'Edited\n');
  assert.equal(readFileSync(join(repos, 'Example-new-feature/AGENTS.md'), 'utf8'), edited);
  assert.equal(git('-C', 'Created', 'rev-parse', 'HEAD').trim(), heads.Created);
  assert.equal(['AGENTS.md', 'CLAUDE.md', 'GEMINI.md', '.claude'].some(f => existsSync(join(repos, 'Created', f))), false);
  assert.equal(await run(`return document.getElementById('create').open`), true);
  // A locked index fails one feature's commit: the other still counts as restored.
  const lock = git('-C', 'Created-my-new-feature', 'rev-parse', '--path-format=absolute', '--git-path', 'index.lock').trim();
  writeFileSync(lock, '');
  try {
    await run(`document.getElementById('restore-workflow').click()`);
    const error = await until(`const e = document.querySelector('#create .form-error'); return !e.hidden && e.textContent`);
    assert.match(error, /^Restored and committed in 1 feature\. Could not restore or commit in these features:\nmy-new-feature: restored, but not committed: /);
    assert.equal(await run(`return document.querySelector('#create [role=status]').textContent`), '');
  } finally {
    rmSync(lock);
  }
  await run(`document.getElementById('create').close()`);
  // A project without open features.
  await navigate('#/projects/Other');
  await until(`return document.getElementById('project-select').value === 'Other'`);
  await run(`document.getElementById('preferences').click()`);
  await until(`return document.getElementById('restore-workflow')?.textContent === 'Restore agent workflow settings in Other'`);
  await run(`document.getElementById('restore-workflow').click()`);
  assert.equal(await until(`return document.querySelector('#create [role=status]').textContent`), 'No open features to restore');
  await run(`document.getElementById('create').close()`);
  await navigate('#/projects/Created/features/first');
  await until(`return document.querySelector('.main-bar h2')?.firstChild.textContent === 'First'`);
});

test('Preferences edits the project description and commits it on main', async () => {
  // Run alone, the app has no repos folder yet.
  const config = join(configHome, 'com.modestowicz.slipway/config.json');
  if (!existsSync(config)) {
    writeFileSync(config, JSON.stringify({ repo_dir: repos }));
    await reload();
    await until(`return document.getElementById('project-select')?.value`);
  }
  await navigate('#/projects/Other');
  await until(`return document.getElementById('project-select').value === 'Other'`);
  const open = async () => {
    await run(`document.getElementById('preferences').click()`);
    return until(`const t = document.getElementById('project-description'); return t && [t.value]`);
  };
  assert.deepEqual(await open(), ['']);
  await run(`const f = document.querySelector('#create form'); f.description.value = 'Other project\\n\\nMore'; f.querySelector('button[type=submit]').click()`);
  await until(`return !document.getElementById('create').open`);
  assert.equal(readFileSync(join(repos, 'Other/backlog/meta.md'), 'utf8'), 'Other project\n\nMore');
  assert.equal(git('-C', 'Other', 'log', '-1', '--format=%s').trim(), 'Update project description');
  assert.equal(git('-C', 'Other', 'status', '--porcelain'), '');
  assert.deepEqual(await open(), ['Other project\n\nMore']);
  // Back to empty, as other tests expect.
  await run(`const f = document.querySelector('#create form'); f.description.value = ''; f.querySelector('button[type=submit]').click()`);
  await until(`return !document.getElementById('create').open`);
  assert.equal(readFileSync(join(repos, 'Other/backlog/meta.md'), 'utf8'), '');
  // Back to the feature the next tests start on, when it exists.
  if (existsSync(join(repos, 'Created-first'))) {
    await navigate('#/projects/Created/features/first');
    await until(`return document.querySelector('.main-bar h2')?.firstChild.textContent === 'First'`);
  }
});

test('Phone shows a pairing QR code and URL, and a new one on each open', async () => {
  const open = async () => {
    await run(`document.getElementById('phone').click()`);
    await until(`return document.querySelector('#create .qr svg') && document.querySelector('#create code').textContent`);
    const url = await run(`return document.querySelector('#create code').textContent`);
    await run(`document.querySelector('#create button[type=submit]').click()`);
    await until(`return !document.getElementById('create').open`);
    return url;
  };
  const first = await open();
  assert.match(first, /^https:\/\/modestowicz\.github\.io\/slipway\/phone\/#pair=endpoint[a-z0-9]+\.[a-z2-7]{26}$/);
  assert.notEqual(await open(), first);
  assert.equal(readFileSync(join(configHome, 'com.modestowicz.slipway/phone.key')).length, 32);
});

test('Phone lists the paired phones, and Unpair removes one after confirmation', async () => {
  const config = readConfig();
  config.devices = [{ id: 'a'.repeat(64), name: 'Pixel', paired_at: 1700000000 }, { id: 'b'.repeat(64), name: 'iPhone', paired_at: 1700000000 }];
  writeFileSync(join(configHome, 'com.modestowicz.slipway/config.json'), JSON.stringify(config));
  await run(`document.getElementById('phone').click()`);
  await until(`return document.querySelectorAll('.devices strong').length === 2`);
  assert.deepEqual(await run(`return [...document.querySelectorAll('.devices strong')].map(s => s.textContent)`), ['Pixel', 'iPhone']);
  await run(`document.querySelector('.devices li .unpair').click()`);
  assert.equal(await run(`return document.querySelector('.devices li span').textContent`), 'Unpair Pixel?');
  await run(`document.querySelector('.devices li .danger').click()`);
  await until(`return document.querySelectorAll('.devices li').length === 1`);
  assert.deepEqual(readConfig().devices.map(d => d.name), ['iPhone']);
  await run(`document.querySelector('#create button[type=submit]').click()`);
});

// The container has no system D-Bus, so the OS refuses there. A host that grants it runs the on path, which still needs a check on macOS, Windows and a Linux desktop that the system stays awake.
test('Keep awake is before Phone in the sidebar\'s top row, and a refused request shows the error and stays off', async () => {
  assert.deepEqual(await run(`return [...document.querySelector('.sidebar-top').querySelectorAll('button')].map(b => b.id)`), ['keep-awake', 'phone', 'preferences']);
  const pressed = () => run(`return document.getElementById('keep-awake').getAttribute('aria-pressed')`);
  assert.equal(await pressed(), 'false');
  await run(`document.getElementById('keep-awake').click()`);
  const outcome = await until(`const b = document.getElementById('keep-awake'), e = document.getElementById('error');
    return !b.disabled && (b.getAttribute('aria-pressed') === 'true' ? 'on' : !e.hidden && e.textContent)`);
  if (outcome === 'on') {
    assert.equal(readConfig().keep_awake, true);
    await run(`document.getElementById('keep-awake').click()`);
    await until(`const b = document.getElementById('keep-awake'); return !b.disabled && b.getAttribute('aria-pressed') === 'false'`);
  } else {
    assert.match(outcome, /keeping the system awake failed/);
    assert.equal(await pressed(), 'false');
  }
  assert.equal('keep_awake' in readConfig(), false);
});

test('Merge is disabled while a phase is not done', async () => {
  write('Created-first/backlog/first/10-a.md', phase('todo', 'A'));
  await until(`return document.querySelectorAll('.column.todo .card').length === 1`);
  assert.equal(await run(`return document.getElementById('merge-feature').disabled`), true);
  assert.equal(await run(`return document.getElementById('merge-feature').title`), 'All phases must be Done');
});

const confirmMerge = async () => {
  await run(`document.getElementById('merge-feature').click()`);
  await until(`return document.getElementById('create').open`);
  assert.equal(await run(`return document.querySelector('#create p').textContent`), 'Squash merge First into main as one commit and remove its worktree and branch?');
  assert.match(await run(`return document.querySelector('#create .path').textContent`), /Created-first$/);
  await run(`document.querySelector('#create button[type=submit]').click()`);
};

test('Merge of a worktree with uncommitted changes shows the error and keeps the feature', async () => {
  write('Created-first/backlog/first/10-a.md', phase('done', 'A'));
  await until(`return document.getElementById('merge-feature').disabled === false`);
  await confirmMerge();
  const error = await until(`const e = document.querySelector('#create .form-error'); return !e.hidden && e.textContent`);
  assert.match(error, /Created-first has uncommitted changes/);
  await run(`document.getElementById('create').close()`);
  assert.equal(await run('return location.hash'), '#/projects/Created/features/first');
  assert.ok(existsSync(join(repos, 'Created-first')));
});

test('Merge merges into main, removes the worktree and opens the archive', async () => {
  // An uncommitted archive folder, listed after the merged feature (newest first, undated last): the merge must still land on the feature it merged.
  write('Created/backlog/a-older/meta.md', 'Older');
  git('-C', 'Created-first', 'add', '-A');
  git('-C', 'Created-first', 'commit', '-q', '-m', 'Work');
  const old = git('-C', 'Created', 'rev-parse', 'HEAD').trim();
  // Its saved view, cleared once it is in the archive.
  await until(`return location.hash === '#/projects/Created/features/first'`);
  const config = readConfig();
  assert.equal(config.views.Created.feature, 'first');
  config.views.Created.phases = { first: '10-a.md' };
  writeFileSync(join(configHome, 'com.modestowicz.slipway/config.json'), JSON.stringify(config));
  await confirmMerge();
  await until(`return location.hash === '#/projects/Created/archive/first' && document.querySelector('.board-view.single')`);
  assert.equal(await run(`return document.getElementById('create').open`), false);
  assert.deepEqual(await sidebarFeatures(), ['First', 'A older']);
  assert.ok(!existsSync(join(repos, 'Created-first')));
  // One squashed commit named after the feature, not the worktree's commit.
  assert.equal(git('-C', 'Created', 'log', '-1', '--format=%s').trim(), 'First');
  assert.equal(git('-C', 'Created', 'log', '-1', '--format=%P').trim(), old);
  assert.equal(git('-C', 'Created', 'branch', '--list', 'first'), '');
  // Back on the Backlog tab, the other open feature: the merged one's feature and phase are gone.
  await sidebarTab('Backlog');
  await until(`return location.hash === '#/projects/Created/features/my-new-feature'`);
  await untilConfig(c => c.views?.Created?.feature === 'my-new-feature' && c.views.Created.phases === undefined);
});

test('Remove deletes the worktree and branch with their changes, merges nothing and opens the backlog', async () => {
  feature('Created', 'doomed', '# Doomed\n\nTo be removed');
  git('-C', 'Created-doomed', 'add', '-A');
  git('-C', 'Created-doomed', 'commit', '-q', '-m', 'Unmerged work');
  write('Created-doomed/uncommitted.txt', 'lost');
  const old = git('-C', 'Created', 'rev-parse', 'HEAD').trim();
  await navigate('#/projects/Created/features/doomed');
  await untilConfig(c => c.views?.Created?.feature === 'doomed');
  await run(`document.getElementById('remove-feature').click()`);
  await until(`return document.getElementById('create').open`);
  assert.equal(await run(`return document.querySelector('#create p').textContent`),
    'Delete the worktree and the branch doomed of Doomed? Uncommitted changes and commits not merged into main are lost.');
  assert.equal(await run(`return document.querySelector('#create button[type=submit]').className`), 'primary danger');
  assert.equal(await run(`return getComputedStyle(document.querySelector('#create button.primary.danger')).color`), 'rgb(255, 255, 255)');
  await run(`document.querySelector('#create button[type=submit]').click()`);
  // The project's backlog, which selects the next open feature.
  await until(`return !document.getElementById('create').open && location.hash === '#/projects/Created/features/my-new-feature'`);
  assert.ok(!existsSync(join(repos, 'Created-doomed')));
  assert.equal(git('-C', 'Created', 'branch', '--list', 'doomed'), '');
  assert.equal(git('-C', 'Created', 'rev-parse', 'HEAD').trim(), old);
  assert.deepEqual(await sidebarFeatures(), ['My new Feature!']);
  await sidebarTab('Archive');
  // The hash changes before the archive list renders.
  await until(`return location.hash.startsWith('#/projects/Created/archive') && document.querySelector('.board-view.single')`);
  assert.deepEqual(await sidebarFeatures(), ['First', 'A older']);
  await untilConfig(c => c.views?.Created?.feature === 'my-new-feature');
});

test('Remove whose branch delete fails leaves the feature and shows the error', async () => {
  feature('Created', 'stuck', '# Stuck\n\nBranch is locked');
  write('Created/.git/refs/heads/stuck.lock', '');
  await navigate('#/projects/Created/features/stuck');
  await until(`return document.getElementById('remove-feature') && location.hash.endsWith('/stuck')`);
  await run(`document.getElementById('remove-feature').click()`);
  await until(`return document.getElementById('create').open`);
  await run(`document.querySelector('#create button[type=submit]').click()`);
  await until(`return !document.getElementById('create').open && location.hash === '#/projects/Created/features/my-new-feature'`);
  assert.match(await run(`return document.getElementById('error').textContent`), /^removed, but the branch was not deleted/);
  assert.ok(!existsSync(join(repos, 'Created-stuck')));
  rmSync(join(repos, 'Created/.git/refs/heads/stuck.lock'));
  git('-C', 'Created', 'branch', '-D', 'stuck');
});

// Types into the focused element with real key events. Each item is a key string, or an array of keys held together.
const type = (...keys) => wd('POST', `/session/${session}/actions`, { actions: [{ type: 'key', id: 'keyboard', actions:
  keys.flatMap(k => (Array.isArray(k) ? [...k.map(value => ({ type: 'keyDown', value })), ...k.toReversed().map(value => ({ type: 'keyUp', value }))]
    : [...k].flatMap(value => [{ type: 'keyDown', value }, { type: 'keyUp', value }]))) }] });
const ENTER = '';
const CTRL = '';

// The terminal's screen lines, trailing spaces trimmed.
const screen = () => run(`return [...document.querySelectorAll('.terminal .xterm-rows > div')].map(r => r.textContent.trimEnd())`);
const untilScreen = (line, count = 1) => until(`return [...document.querySelectorAll('.terminal .xterm-rows > div')]
  .filter(r => r.textContent.trimEnd() === arguments[0]).length === arguments[1]`, line, count);

test('Ctrl+, opens Preferences', async () => {
  await navigate('#/projects/Example/features/new-feature');
  await until(`return document.querySelector('.main-bar h2')?.firstChild.textContent === 'New feature'`);
  await run(`document.getElementById('project-select').focus()`);
  await type([CTRL, ',']);
  await until(`return document.getElementById('create').open && document.querySelector('#create .preferences')`);
  assert.equal(await run(`return document.getElementById('terminal-command').value`), '');
  await run(`document.getElementById('create').close()`);
});

test('Terminal without a command opens Preferences, whose Save stores the command and starts it', async () => {
  await run(`document.getElementById('show-terminal').click()`);
  await until(`return document.getElementById('set-terminal-command')`);
  assert.match(await run(`return document.querySelector('#content .empty p').textContent`), /^No terminal command for Example\.$/);
  assert.equal(await run(`return document.querySelector('.terminal')`), null);
  await run(`document.getElementById('set-terminal-command').click()`);
  await until(`return document.activeElement?.id === 'terminal-command'`);
  await run(`document.getElementById('terminal-command').value = 'pwd; echo ready; cat; exit 3';
    document.querySelector('#create button[type=submit]').click()`);
  await until(`return !document.getElementById('create').open && document.querySelector('.terminal')`);
  const config = JSON.parse(readFileSync(join(configHome, 'com.modestowicz.slipway/config.json'), 'utf8'));
  assert.deepEqual(config.terminal_commands, { Example: 'pwd; echo ready; cat; exit 3' });
});

test('Terminal runs the command in the feature worktree and echoes typed input', async () => {
  await run(`document.getElementById('show-terminal').click()`);
  await untilScreen('ready');
  assert.ok((await screen()).includes(join(repos, 'Example-new-feature')));
  assert.equal(await run(`return document.querySelector('.board')`), null);
  await type('hello', ENTER);
  // Once from the PTY echo, once from cat.
  await untilScreen('hello', 2);
  // Ctrl+, from the focused terminal opens Preferences and does not reach the process.
  await type([CTRL, ',']);
  await until(`return document.getElementById('create').open`);
  await run(`document.getElementById('create').close()`);
});

test('switching to the backlog and back keeps the process and its output', async () => {
  await run(`document.getElementById('show-backlog').click()`);
  await until(`return document.querySelector('.board')`);
  await run(`document.getElementById('show-terminal').click()`);
  await untilScreen('hello', 2);
  await type('again', ENTER);
  await untilScreen('again', 2);
});

test('a reload, then Terminal, shows the earlier output once', async () => {
  await reload();
  // The reloaded page shows the backlog: the old page still shows the terminal.
  await until(`return !document.querySelector('.terminal') && document.getElementById('show-terminal')`);
  await run(`document.getElementById('show-terminal').click()`);
  await untilScreen('again', 2);
  assert.equal((await screen()).filter(l => l === 'hello').length, 2);
  await type('after', ENTER);
  await untilScreen('after', 2);
});

test('exit shows the code, and Terminal starts a new process', async () => {
  await type([CTRL, 'd']);
  await untilScreen('[process exited with code 3]');
  // A re-render of the exited terminal, here from switching features, does not start it again.
  await navigate('#/projects/Example/features/broken');
  await until(`return document.querySelector('.main-bar h2')?.firstChild.textContent === 'Broken'`);
  await navigate('#/projects/Example/features/new-feature');
  await until(`return document.querySelector('.terminal')`);
  await new Promise(r => setTimeout(r, 500));
  assert.equal((await screen()).filter(l => l === 'ready').length, 1);
  await run(`document.getElementById('show-terminal').click()`);
  await untilScreen('ready', 2);
});

// Input straight to the PTY, also while the terminal is not shown. cat and the PTY echo print each line twice.
const writeLines = (from, to) => run(`return window.__TAURI__.core.invoke('terminal_write', { project: 'Example', feature: 'new-feature', data: arguments[0] })`,
  [...Buffer.from(Array.from({ length: to - from + 1 }, (_, i) => `${from + i}\n`).join(''))]);
// Once only: the PTY echoes all input lines before cat prints them.
const untilScreenHas = line => until(`return [...document.querySelectorAll('.terminal .xterm-rows > div')].some(r => r.textContent.trimEnd() === arguments[0])`, line);
const atBottom = `const v = document.querySelector('.terminal .xterm-viewport');
  return v.scrollTop > 0 && Math.abs(v.scrollTop + v.clientHeight - v.scrollHeight) <= 1`;
// The first output line: pwd of the first process.
const untilTopShown = () => until(`return document.querySelector('.terminal .xterm-rows > div')?.textContent.trimEnd() === arguments[0]`, join(repos, 'Example-new-feature'));
const scrollTerminal = top => run(`const v = document.querySelector('.terminal .xterm-viewport'); v.scrollTop = arguments[0] ?? v.scrollHeight`, top);
const awayAndBack = async (whileAway = async () => {}) => {
  await navigate('#/projects/Example/features/broken');
  await until(`return document.querySelector('.main-bar h2')?.firstChild.textContent === 'Broken'`);
  await whileAway();
  await navigate('#/projects/Example/features/new-feature');
  await until(`return document.querySelector('.terminal')`);
};

test('switching features and back keeps the terminal scrolled to the bottom, and it scrolls to the top', async () => {
  await writeLines(1, 200);
  await untilScreenHas('200');
  await until(atBottom);
  await awayAndBack();
  await until(atBottom);
  await untilScreenHas('200');
  await scrollTerminal(0);
  await untilTopShown();
});

test('output that comes while another feature is shown is at the bottom on return', async () => {
  await scrollTerminal();
  await until(atBottom);
  // Time for the output to reach the detached terminal.
  await awayAndBack(() => writeLines(201, 300).then(() => new Promise(r => setTimeout(r, 300))));
  await untilScreenHas('300');
  await until(atBottom);
  await scrollTerminal(0);
  await untilTopShown();
});

test('a terminal scrolled up stays there across Backlog and Terminal', async () => {
  await scrollTerminal(0);
  await untilTopShown();
  await run(`document.getElementById('show-backlog').click()`);
  await until(`return document.querySelector('.board')`);
  await writeLines(301, 310);
  await new Promise(r => setTimeout(r, 300));
  await run(`document.getElementById('show-terminal').click()`);
  await until(`return document.querySelector('.terminal')`);
  await untilTopShown();
  assert.equal(await run(`return document.querySelector('.terminal .xterm-viewport').scrollTop`), 0);
  await scrollTerminal();
  await untilScreenHas('310');
});

test('a terminal scrolled to the middle shows the same lines after switching features and back', async () => {
  await run(`const v = document.querySelector('.terminal .xterm-viewport'); v.scrollTop = Math.round(v.scrollHeight / 2)`);
  // Let the scroll reach the rows before reading them.
  await new Promise(r => setTimeout(r, 300));
  const rows = `[...document.querySelectorAll('.terminal .xterm-rows > div')].map(r => r.textContent.trimEnd()).join('\\n')`;
  const before = await run(`return ${rows}`);
  const scrollTop = `return document.querySelector('.terminal .xterm-viewport').scrollTop`;
  const top = await run(scrollTop);
  assert.ok(top > 0);
  await awayAndBack();
  // xterm aligns scrollTop to whole rows: within one row of where it was.
  await until(`${scrollTop.replace('return ', 'return Math.abs(')} - arguments[0]) < 20`, top);
  await new Promise(r => setTimeout(r, 300));
  assert.equal(await run(`return ${rows}`), before);
});

const mainButton = `return document.getElementById('main-worktree')`;

test('Main worktree opens a terminal in the project folder', async () => {
  await run(`document.getElementById('main-worktree').click()`);
  await untilScreen('ready');
  const lines = await screen();
  assert.ok(lines.includes(join(repos, 'Example')));
  assert.ok(!lines.includes(join(repos, 'Example-new-feature')));
  assert.equal(await run(`return document.querySelector('.board')`), null);
  assert.equal(await run(`return document.getElementById('show-terminal')`), null);
  assert.equal(await run(`return document.querySelector('.main-bar h2').textContent`), 'Main worktree');
  assert.match(await run(`return location.hash`), /\/main$/);
  assert.equal(await run(`${mainButton}.getAttribute('aria-current')`), 'page');
  assert.equal(await run(`return document.querySelector('.features li.selected')`), null);
  // Opening the view focuses its terminal.
  assert.ok(await run(`return document.activeElement?.closest('.terminal') !== null`));
});

test('the main terminal keeps running across features, and Restart starts a new process after an exit', async () => {
  await type('main', ENTER);
  await untilScreen('main', 2);
  await navigate('#/projects/Example/features/new-feature');
  await featureShown('New feature');
  await run(`document.getElementById('main-worktree').click()`);
  await untilScreen('main', 2);
  assert.equal(await run(`return document.getElementById('restart-terminal')`), null);
  await type([CTRL, 'd']);
  await untilScreen('[process exited with code 3]');
  await until(`return document.getElementById('restart-terminal')`);
  await run(`document.getElementById('restart-terminal').click()`);
  await untilScreen('ready', 2);
  assert.equal(await run(`return document.getElementById('restart-terminal')`), null);
});

test('a reload on the Main worktree view stays on it', async () => {
  await run('window.oldPage = true');
  await reload();
  await until(`return !window.oldPage && document.querySelector('#main-worktree[aria-current=page]') && document.querySelector('.terminal')`);
  assert.match(await run(`return location.hash`), /\/main$/);
});

test('the Archive tab has no Main worktree item', async () => {
  await sidebarTab('Archive');
  await until(`return document.querySelector('.sidebar-tabs a.selected')?.textContent === 'Archive'`);
  assert.equal(await run(mainButton), null);
});

test('Edit description adds the derived name heading to a meta.md without one', async () => {
  await navigate('#/projects/Example/features/new-feature');
  // With a terminal open from the tests above, back to the backlog, where Edit description is.
  await run(`document.getElementById('show-backlog')?.click()`);
  await until(`return document.getElementById('edit-description')`);
  await run(`document.getElementById('edit-description').click()`);
  await until(`return document.getElementById('create').open`);
  await run(`document.querySelector('#create button[type=submit]').click()`);
  await until(`return !document.getElementById('create').open`);
  assert.equal(readFileSync(join(repos, 'Example-new-feature/backlog/new-feature/meta.md'), 'utf8'), '# New feature\n\nNew feature plan');
});
