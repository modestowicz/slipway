import * as api from './api.js';

const STATUSES = ['todo', 'inprogress', 'blocked', 'done'];
const LABELS = { todo: 'To do', inprogress: 'In progress', blocked: 'Blocked', done: 'Done' };

// The header is the title bar: macOS draws its own window buttons over its left end, so the logo moves to the row below; other platforms get the app's buttons.
if (navigator.userAgent.includes('Mac')) {
  document.documentElement.classList.add('mac');
  document.querySelector('.bar').prepend(document.querySelector('header h1'));
}

const $ = id => document.getElementById(id);

const state = { repoDir: null, projects: [], project: null, tab: 'board', features: [], feature: null, archive: [] };
let loadSeq = 0;
let loadedKey = '';

function h(tag, props = {}, ...children) {
  const el = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (key.startsWith('on')) el.addEventListener(key.slice(2), value);
    else if (key in el) el[key] = value;
    else el.setAttribute(key, value);
  }
  el.append(...children.flat().filter(c => c != null && c !== false));
  return el;
}

// Agent-written markdown must not run script or load anything in a webview that can call the backend:
// raw HTML and images show as text, links have no href (the URL shows on hover). Single newlines stay line breaks.
const escape = text => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const md = new marked.Marked({ breaks: true, renderer: {
  html: ({ text }) => escape(text),
  image: ({ text }) => escape(text),
  link({ href, tokens }) { return `<a title="${escape(href)}">${this.parser.parseInline(tokens)}</a>`; },
} });
const markdown = (text, cls = '') => h('div', { class: `markdown ${cls}`.trim(), innerHTML: md.parse(text.trim()).trim() });

// Valid names need no URL encoding: [A-Za-z0-9._-] only.
const projectHash = name => `#/projects/${name}`;
const featureHash = (project, feature) => `${projectHash(project)}/features/${feature}`;
const archiveHash = (project, feature) => `${projectHash(project)}/archive${feature ? `/${feature}` : ''}`;

function go(hash = '') {
  if (location.hash === hash) load();
  else location.hash = hash;
}

// --- Terminal ---

// Per feature key `<project>/<feature>`: the xterm instance, kept across renders and feature switches.
const terminals = new Map();
// Feature keys whose view shows the terminal instead of the backlog.
const terminalShown = new Set();
const featureKey = (project, feature) => `${project}/${feature}`;

function terminalFor(project, feature) {
  const key = featureKey(project, feature);
  let t = terminals.get(key);
  if (t) return t;
  const term = new Terminal({ cursorBlink: true, fontFamily: "ui-monospace, 'SF Mono', Menlo, Consolas, monospace", fontSize: 13 });
  const fit = new FitAddon.FitAddon();
  term.loadAddon(fit);
  // exited: the process ended and stays ended until the user clicks Terminal.
  t = { term, fit, el: h('div', { class: 'terminal' }), opened: false, running: false, exited: false, id: null, input: Promise.resolve() };
  // Chained, so keystrokes reach the PTY in order: commands run concurrently in the backend.
  const send = bytes => { if (t.running) t.input = t.input.then(() => api.terminalWrite(project, feature, bytes)).catch(() => {}); };
  const encoder = new TextEncoder();
  term.onData(data => send([...encoder.encode(data)]));
  // Non-UTF-8 input such as legacy mouse reports: one byte per character.
  term.onBinary(data => send(Array.from(data, c => c.charCodeAt(0) & 0xff)));
  term.onResize(({ cols, rows }) => { if (t.running) api.terminalResize(project, feature, cols, rows).catch(() => {}); });
  // Fit only while shown: a detached element measures 0 and would shrink the PTY.
  new ResizeObserver(() => { if (t.el.isConnected && t.el.offsetWidth) t.fit.fit(); }).observe(t.el);
  terminals.set(key, t);
  return t;
}

// Called once the terminal's element is in the page. Starts the process if none runs for this feature.
async function attachTerminal(project, feature) {
  const t = terminalFor(project, feature);
  const reattached = t.opened;
  if (!t.opened) {
    t.term.open(t.el);
    t.opened = true;
  }
  t.fit.fit();
  if (reattached) {
    // The detached element lost its scrollTop and missed output: moving the buffer away and back makes xterm (5.5.0: onScroll syncs the scroll area) sync its viewport again.
    const { viewportY: y, baseY } = t.term.buffer.active;
    t.term.scrollToLine(y ? 0 : baseY);
    t.term.scrollToLine(y);
  }
  if (t.running || t.exited) return;
  t.running = true;
  t.id = null;
  try {
    t.id = await api.terminalOpen(project, feature, t.term.cols, t.term.rows, data => t.term.write(data));
  } catch (err) {
    t.running = false;
    t.exited = true;
    t.term.write(`\r\n[could not start: ${message(err)}]\r\n`);
  }
}

function showTerminal(show) {
  const key = featureKey(state.project.name, state.feature.name);
  if (show) {
    terminalShown.add(key);
    const t = terminals.get(key);
    if (t) t.exited = false;
  } else {
    terminalShown.delete(key);
  }
  render();
  // Queued after the render's attach, which opens the terminal.
  if (show) queueMicrotask(() => terminalFor(state.project.name, state.feature.name).term.focus());
}

// The exit code itself comes through the output channel, after the last output.
api.onTerminalExit(({ project, feature, id }) => {
  const t = terminals.get(featureKey(project, feature));
  // An earlier process of this feature. A null id: terminal_open has not answered yet for a fast exit.
  if (!t || (t.id !== null && t.id !== id)) return;
  t.running = false;
  t.exited = true;
});

let errorTimer;
function showError(message) {
  $('error').textContent = message;
  $('error').hidden = false;
  clearTimeout(errorTimer);
  errorTimer = setTimeout(() => { $('error').hidden = true; }, 6000);
}

// Commands reject with a string, the dialog plugin may reject with an Error.
const message = err => (err instanceof Error ? err.message : String(err));

// --- Data ---

async function load() {
  const seq = ++loadSeq;
  try {
    const [, pname, archive, aname, fname] = /^#\/projects\/([^/]+)(?:(\/archive)(?:\/([^/]+))?|\/features\/([^/]+))?$/.exec(location.hash) ?? [];
    const next = { repoDir: await api.getRepoDir(), projects: [], project: null, tab: archive ? 'archive' : 'board', features: [], feature: null, archive: [] };
    if (next.repoDir) {
      next.projects = await api.listProjects();
      next.project = next.projects.find(p => p.name === pname) ?? next.projects.find(p => p.last) ?? next.projects[0] ?? null;
    }
    let hash = '';
    if (next.project && next.tab === 'archive') {
      next.archive = await api.getArchive(next.project.name);
      next.feature = (next.project.name === pname && next.archive.find(f => f.name === aname)) || next.archive[0] || null;
      hash = archiveHash(next.project.name, next.feature?.name);
    } else if (next.project) {
      next.features = await api.listFeatures(next.project.name);
      // A feature name from the hash counts only in the project it was linked from.
      const summary = (next.project.name === pname && next.features.find(f => f.name === fname))
        || next.features.find(f => f.name === next.project.last_feature) || next.features[0];
      next.feature = summary ? await api.getFeature(next.project.name, summary.name) : null;
      hash = next.feature ? featureHash(next.project.name, next.feature.name) : projectHash(next.project.name);
    }
    if (seq !== loadSeq) return; // a newer load started meanwhile
    if (location.hash !== hash) history.replaceState(null, '', hash || location.pathname + location.search);
    if (next.project && !next.project.last) saveView(api.setLastProject(next.project.name));
    if (next.tab === 'board' && next.feature && next.feature.name !== next.project.last_feature) {
      saveView(api.setLastFeature(next.project.name, next.feature.name));
    }
    // Skip the re-render when nothing changed, so a refresh does not reset text selection or scroll.
    // The saved view is left out: saving it changes nothing on screen.
    const key = JSON.stringify(next, (k, v) => (['last', 'last_feature', 'open_phase', 'description_expanded'].includes(k) ? undefined : v));
    if (key === loadedKey) return;
    loadedKey = key;
    const focused = state.project && state.feature && phaseKey();
    Object.assign(state, next);
    // A feature that gets focus on the Backlog tab reopens its saved phase; a refresh keeps the panel as it is.
    if (state.tab === 'board' && state.feature && phaseKey() !== focused) {
      // A save from this session may not be in the config yet.
      const file = savedPhases.has(phaseKey()) ? savedPhases.get(phaseKey()) : state.feature.open_phase;
      openPhase = file ? { key: phaseKey(), file } : null;
    }
    render();
  } catch (err) {
    showError(`Load failed: ${message(err)}`);
  }
}

// The view is saved in the background: a failure shows, but does not stop the app.
const saveView = promise => promise.catch(err => showError(`Saving the view failed: ${message(err)}`));

// `phaseKey()` to the open phase saved in this session, null when closed.
const savedPhases = new Map();

// `<tab>:<project>/<feature>` to the description's expanded state set in this session; it wins over the config for the same reason.
const descriptionShown = new Map();

// Saves the open feature's open phase (null: closed). The Archive tab saves nothing.
function savePhase(file) {
  if (state.tab !== 'board') return;
  savedPhases.set(phaseKey(), file);
  saveView(api.setOpenPhase(state.project.name, state.feature.name, file));
}

async function pickRepoDir() {
  try {
    const path = await api.pickFolder();
    if (!path) return;
    await api.setRepoDir(path);
    go();
  } catch (err) {
    showError(`Could not set the repos folder: ${message(err)}`);
  }
}

// The worktree folder a new feature gets, with the repos folder's own separator.
function worktreePath(project, name) {
  const sep = state.repoDir.includes('\\') ? '\\' : '/';
  return `${state.repoDir.replace(/[\\/]+$/, '')}${sep}${project}-${name}`;
}

// A feature's folder and branch name from its title: accents dropped, lowercase, other runs of characters to `-`.
// NFKD does not split letters like ł or ß into a base letter and an accent, so they are mapped first.
const slugify = title => title.replace(/[łŁßæÆøØđĐœŒ]/g, c => ({ ł: 'l', ß: 'ss', æ: 'ae', ø: 'o', đ: 'd', œ: 'oe' })[c.toLowerCase()])
  .normalize('NFKD').replace(/[\u0300-\u036f]/g, '').toLowerCase()
  .replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');

// One form for a new project and a new feature; the feature form takes a free-text name and shows the worktree path derived from it.
function openCreate(kind) {
  const project = state.project?.name;
  const isFeature = kind === 'feature';
  const name = h('input', isFeature
    ? { name: 'name', required: true, maxLength: 100, autocomplete: 'off', spellcheck: true }
    : { name: 'name', required: true, pattern: '[A-Za-z0-9][A-Za-z0-9._\\-]*', autocomplete: 'off', spellcheck: false });
  const description = h('textarea', { name: 'description', rows: 6, required: isFeature });
  const path = isFeature && h('code', { class: 'path' });
  const error = h('p', { class: 'form-error', role: 'alert', hidden: true });
  const updatePath = () => {
    if (path) path.textContent = worktreePath(project, slugify(name.value) || '<name>');
    error.hidden = true;
  };
  name.addEventListener('input', updatePath);
  updatePath();
  const submit = h('button', { type: 'submit', class: 'primary' }, 'Create');
  const dialog = $('create');

  async function create(e) {
    e.preventDefault();
    const slug = slugify(name.value);
    if (isFeature && !slug) {
      error.textContent = 'The name needs a Latin letter or digit.';
      error.hidden = false;
      return;
    }
    error.hidden = true;
    submit.disabled = true;
    try {
      if (isFeature) await api.createFeature(project, slug, name.value.replace(/\s+/g, ' ').trim(), description.value);
      else await api.createProject(name.value, description.value);
      // The user may have dismissed this form and opened another one meanwhile: leave that one alone.
      if (!form.isConnected) return load();
      dialog.close();
      go(isFeature ? featureHash(project, slug) : projectHash(name.value));
    } catch (err) {
      if (!form.isConnected) return showError(message(err));
      // Git's stderr goes here, for example a missing user.name.
      error.textContent = message(err);
      error.hidden = false;
    } finally {
      submit.disabled = false;
    }
  }

  const form = h('form', { class: `create ${kind}`, onsubmit: create },
    h('h2', {}, isFeature ? `New feature in ${project}` : 'New project'),
    h('label', {}, h('span', {}, 'Name'), name),
    path && h('div', { class: 'field' }, h('span', {}, 'Worktree'), path),
    h('label', {}, h('span', {}, isFeature ? 'Description and plan' : 'Description (optional)'), description),
    error,
    h('div', { class: 'actions' },
      h('button', { type: 'button', onclick: () => dialog.close() }, 'Cancel'),
      submit));
  dialog.replaceChildren(form);
  dialog.showModal();
}

function openEditDescription() {
  const { project, feature } = state;
  const description = h('textarea', { name: 'description', rows: 10, required: true, value: feature.description });
  const error = h('p', { class: 'form-error', role: 'alert', hidden: true });
  const submit = h('button', { type: 'submit', class: 'primary' }, 'Save');
  const dialog = $('create');

  async function save(e) {
    e.preventDefault();
    error.hidden = true;
    submit.disabled = true;
    try {
      await api.setFeatureDescription(project.name, feature.name, description.value);
      if (form.isConnected) dialog.close();
      load();
    } catch (err) {
      if (!form.isConnected) return showError(message(err));
      error.textContent = message(err);
      error.hidden = false;
    } finally {
      submit.disabled = false;
    }
  }

  const form = h('form', { class: 'create edit', onsubmit: save },
    h('h2', {}, `Edit ${feature.title}`),
    h('label', {}, h('span', {}, 'Description and plan'), description),
    error,
    h('div', { class: 'actions' },
      h('button', { type: 'button', onclick: () => dialog.close() }, 'Cancel'),
      submit));
  dialog.replaceChildren(form);
  dialog.showModal();
}

// The CLAUDE.md block for new features; optionally written to every open feature of every project.
async function openInstructions() {
  let text;
  try {
    text = await api.getInstructions();
  } catch (err) {
    return showError(`Could not read the instructions: ${message(err)}`);
  }
  const instructions = h('textarea', { name: 'instructions', rows: 20, required: true, spellcheck: false, value: text });
  const apply = h('input', { type: 'checkbox', name: 'apply' });
  const error = h('p', { class: 'form-error', role: 'alert', hidden: true });
  const submit = h('button', { type: 'submit', class: 'primary' }, 'Save');
  const dialog = $('create');

  async function save(e) {
    e.preventDefault();
    error.hidden = true;
    submit.disabled = true;
    try {
      const { errors } = await api.setInstructions(instructions.value, apply.checked);
      if (!errors.length) {
        if (form.isConnected) dialog.close();
        return;
      }
      // The text is saved and the other features are updated: only the failed ones are left to report.
      const failed = `Saved, but these features were not updated:\n${errors.join('\n')}`;
      if (!form.isConnected) return showError(failed);
      error.textContent = failed;
      error.hidden = false;
    } catch (err) {
      if (!form.isConnected) return showError(message(err));
      error.textContent = message(err);
      error.hidden = false;
    } finally {
      submit.disabled = false;
    }
  }

  const form = h('form', { class: 'create instructions', onsubmit: save },
    h('h2', {}, 'Claude Code instructions'),
    h('label', {}, h('span', {}, 'Added to CLAUDE.md in new features'), instructions),
    h('label', { class: 'check' }, apply, h('span', {}, 'Also replace them in all open features of all projects')),
    error,
    h('div', { class: 'actions' },
      h('button', { type: 'button', onclick: () => dialog.close() }, 'Cancel'),
      submit));
  dialog.replaceChildren(form);
  dialog.showModal();
}

// Why the feature cannot be merged yet, or null. The backend checks the same.
function mergeBlocker(feature) {
  if (!feature.phases.length) return 'The feature has no phases yet';
  if (feature.error || feature.phases.some(p => p.error)) return 'Fix the errors first';
  if (feature.phases.some(p => p.status !== 'done')) return 'All phases must be Done';
  return null;
}

function openMerge() {
  const { project, feature } = state;
  const error = h('p', { class: 'form-error', role: 'alert', hidden: true });
  const submit = h('button', { type: 'submit', class: 'primary' }, 'Merge');
  const dialog = $('create');

  async function merge(e) {
    e.preventDefault();
    error.hidden = true;
    submit.disabled = true;
    // Escape closes the dialog but keeps the form in it.
    const shown = () => form.isConnected && dialog.open;
    // The backend killed the feature's terminal process once the merge was in. Not disposed: its last output may still come.
    const forgetTerminal = () => {
      const key = featureKey(project.name, feature.name);
      terminals.delete(key);
      terminalShown.delete(key);
    };
    try {
      await api.mergeFeature(project.name, feature.name);
      forgetTerminal();
      if (!shown()) return load();
      dialog.close();
      go(archiveHash(project.name, feature.name));
    } catch (err) {
      if (message(err).startsWith('merged, but')) forgetTerminal();
      if (!shown()) return showError(message(err));
      // Git's stderr, for example uncommitted changes or a conflict.
      error.textContent = message(err);
      error.hidden = false;
    } finally {
      submit.disabled = false;
    }
  }

  const form = h('form', { class: 'create merge', onsubmit: merge },
    h('h2', {}, `Merge ${feature.title}`),
    h('p', {}, `Squash merge ${feature.title} into main as one commit and remove its worktree?`),
    h('code', { class: 'path' }, feature.path),
    error,
    h('div', { class: 'actions' },
      h('button', { type: 'button', onclick: () => dialog.close() }, 'Cancel'),
      submit));
  dialog.replaceChildren(form);
  dialog.showModal();
}

// --- Render ---

let projectOptionsKey = '';

function render() {
  // A re-render moves the terminal element, which drops its focus: give it back.
  const focused = document.activeElement;
  renderHeader();
  renderSidebar();
  renderMain();
  if (focused?.isConnected) {
    if (document.activeElement !== focused) focused.focus();
  } else if (focused?.matches('.back')) {
    // The panel's chevron and the cards are rebuilt: focus their new copies.
    document.querySelector('.board-view.open .back')?.focus();
  } else if (focused?.matches('#sidebar a')) {
    // A tab or feature link: the sidebar is rebuilt.
    document.querySelector(`#sidebar a[href="${focused.getAttribute('href')}"]`)?.focus();
  } else if (focused?.matches('.card')) {
    [...document.querySelectorAll('.card')].find(c => c.dataset.file === focused.dataset.file)?.focus();
  }
}

function renderHeader() {
  const select = $('project-select');
  // Rebuild options only when they change, so a refresh does not close an open dropdown.
  const key = JSON.stringify(state.projects.map(p => p.name));
  if (key !== projectOptionsKey) {
    projectOptionsKey = key;
    select.replaceChildren(...state.projects.map(p => h('option', { value: p.name }, p.name)));
  }
  select.value = state.project?.name ?? '';
  select.disabled = !state.project;
  $('repo-dir').hidden = !state.repoDir;
  $('new-project').hidden = !state.repoDir;
  $('instructions').hidden = !state.repoDir;
  $('repo-dir').title = state.repoDir ?? '';
  const command = $('terminal-command');
  command.parentElement.hidden = !state.project;
  // Leave the field alone while the user types in it.
  if (document.activeElement !== command) command.value = state.project?.terminal_command ?? '';
}

async function saveTerminalCommand() {
  try {
    await api.setTerminalCommand(state.project.name, $('terminal-command').value);
    load();
  } catch (err) {
    showError(`Could not save the terminal command: ${message(err)}`);
  }
}

function errorIcon(error) {
  return error && h('span', { class: 'error-icon', role: 'img', title: error, 'aria-label': `Error: ${error}` }, '!');
}

function renderSidebar() {
  const { project, tab, features, archive, feature } = state;
  $('sidebar').hidden = !project;
  if (!project) return $('sidebar').replaceChildren();
  const archived = tab === 'archive';
  // Merged features all live in main, so the phase count tells them apart better than the path.
  const item = (f, href, detail) => h('li', { class: f.name === feature?.name ? 'selected' : '' },
    h('a', { href }, h('strong', {}, f.title, errorIcon(f.error)), h('small', {}, detail)));
  $('sidebar').replaceChildren(
    h('nav', { class: 'sidebar-tabs' },
      h('a', { href: projectHash(project.name), class: archived ? '' : 'selected' }, 'Backlog'),
      h('a', { href: archiveHash(project.name), class: archived ? 'selected' : '' }, 'Archive')),
    archived ? '' : h('div', { class: 'sidebar-head' }, h('h2', {}, 'Features'),
      h('button', { type: 'button', id: 'new-feature', onclick: () => openCreate('feature') }, 'New feature')),
    h('ul', { class: 'features' }, archived
      ? archive.map(f => item(f, archiveHash(project.name, f.name), `${f.phases.length} ${f.phases.length === 1 ? 'phase' : 'phases'}`))
      : features.map(f => item(f, featureHash(project.name, f.name), f.path))),
  );
}

function renderMain() {
  const { repoDir, project } = state;
  if (!repoDir) {
    return $('main').replaceChildren(h('div', { class: 'empty' },
      h('p', {}, 'Pick the folder that holds your project repos and feature worktrees.'),
      h('button', { type: 'button', class: 'primary', onclick: pickRepoDir }, 'Choose repos folder')));
  }
  if (!project) {
    return $('main').replaceChildren(h('div', { class: 'empty' }, h('p', {}, `No projects in ${repoDir}.`)));
  }
  $('main').replaceChildren(...renderBoard());
}

function renderBoard() {
  const { project, feature, tab } = state;
  const archived = tab === 'archive';
  if (!feature) return [h('div', { class: 'empty' }, h('p', {}, archived ? 'No merged features yet.' : 'No open features in this project.'))];
  // A merged feature is read-only and has no worktree to run a terminal in.
  const hasCommand = !archived && !!project.terminal_command;
  const terminal = hasCommand && terminalShown.has(featureKey(project.name, feature.name));
  const head = h('div', { class: 'feature-head' },
    h('div', { class: 'feature-title' },
      h('h2', {}, feature.title, errorIcon(feature.error)),
      hasCommand && h('div', { class: 'view-switch', role: 'group' },
        h('button', { type: 'button', id: 'show-backlog', class: terminal ? '' : 'selected', onclick: () => showTerminal(false) }, 'Backlog'),
        h('button', { type: 'button', id: 'show-terminal', class: terminal ? 'selected' : '', onclick: () => showTerminal(true) }, 'Terminal'))),
    h('code', {}, feature.path),
    !terminal && feature.description && renderDescription(project.name, feature.name, feature.description),
    !terminal && !archived && h('div', { class: 'feature-actions' },
      h('button', { type: 'button', id: 'edit-description', onclick: openEditDescription }, 'Edit description'),
      h('button', { type: 'button', id: 'merge-feature', onclick: openMerge, disabled: !!mergeBlocker(feature), title: mergeBlocker(feature) ?? '' }, 'Merge')));
  if (terminal) {
    const t = terminalFor(project.name, feature.name);
    queueMicrotask(() => attachTerminal(project.name, feature.name));
    return [head, t.el];
  }
  const phase = openPhase?.key === phaseKey() && feature.phases.find(p => p.file === openPhase.file);
  // Its file is gone: forget it, so the panel does not reopen if the file comes back.
  if (openPhase?.key === phaseKey() && !phase) {
    openPhase = null;
    savePhase(null);
  }
  // The panel grows from the column of the open phase.
  const at = phase ? columns().indexOf(columnOf(phase)) : 0;
  return [
    head,
    feature.phases.length ? '' : h('div', { class: 'empty' }, h('p', {}, 'No phases yet.')),
    h('div', { class: `board-view${archived ? ' single' : ''}${phase ? ' open' : ''}`, style: `--at: ${at}; --cols: ${columns().length}` },
      h('div', { class: 'board', inert: !!phase }, columns().map((status, i) => renderColumn(status, i, at))),
      h('section', { class: 'phase-detail', inert: !phase }, phase && renderPhaseDetail(phase))),
  ];
}

// The phase whose details replace the columns: `{key, file}` with `phaseKey()`, or null.
let openPhase = null;
// An open and a merged feature may share a name: keep their open phases apart.
const phaseKey = () => `${state.tab}:${featureKey(state.project.name, state.feature.name)}`;

function showPhase(file) {
  openPhase = { key: phaseKey(), file };
  savePhase(file);
  render();
  // Built open: restart from closed so the panel slides in.
  const view = document.querySelector('.board-view');
  view.classList.remove('open');
  setColumnHeight(view);
  void view.offsetWidth;
  view.classList.add('open');
  view.querySelector('.back').focus();
}

// Slides the columns back in; the panel keeps its content until the next render.
function hidePhase() {
  const file = openPhase.file;
  openPhase = null;
  savePhase(null);
  const view = document.querySelector('.board-view');
  setColumnHeight(view);
  view.classList.remove('open');
  view.querySelector('.board').inert = false;
  const panel = view.querySelector('.phase-detail');
  panel.inert = true;
  [...view.querySelectorAll('.card')].find(c => c.dataset.file === file)?.focus();
  // Once the 0.3 s close is over, empty the panel: hidden, it still sets the height of the cell it shares with the columns.
  setTimeout(() => panel.inert && panel.replaceChildren(), 300);
}

// The panel starts and ends as tall as the column it grows from.
function setColumnHeight(view) {
  view.style.setProperty('--h', `${view.querySelectorAll('.column')[view.style.getPropertyValue('--at')].offsetHeight}px`);
}

// The description cut at 4 lines, with a toggle when it is longer. The Archive tab keeps the state only in this session.
function renderDescription(projectName, featureName, text) {
  const key = `${state.tab}:${featureKey(projectName, featureName)}`;
  let expanded = descriptionShown.has(key) ? descriptionShown.get(key) : !!state.feature.description_expanded;
  const body = markdown(text, 'feature-description');
  const label = h('span');
  const toggle = h('button', { type: 'button', class: 'description-toggle', hidden: true,
    onclick() {
      expanded = !expanded;
      descriptionShown.set(key, expanded);
      update();
      if (state.tab === 'board') saveView(api.setDescriptionExpanded(projectName, featureName, expanded));
    } }, label);
  toggle.insertAdjacentHTML('beforeend', '<svg viewBox="0 0 12 12" width="12" height="12"><path d="M2.5 4.5L6 8l3.5-3.5"/></svg>');
  const update = () => {
    body.classList.toggle('collapsed', !expanded);
    label.textContent = expanded ? 'Show less' : 'Show more';
    toggle.setAttribute('aria-expanded', expanded);
    toggle.hidden = !expanded && body.scrollHeight <= body.clientHeight + 1;
  };
  update();
  // Rechecks the overflow when the width changes; each render replaces the element.
  const observer = new ResizeObserver(() => (body.isConnected ? update() : observer.disconnect()));
  observer.observe(body);
  return h('div', { class: 'description-box' }, body, toggle);
}

function renderPhaseDetail(phase) {
  const status = columnOf(phase);
  return h('div', { class: `detail ${status}` },
    h('div', { class: 'detail-head' },
      h('button', { type: 'button', class: 'back', 'aria-label': 'Back to board', onclick: hidePhase,
        innerHTML: '<svg viewBox="0 0 12 12" width="14" height="14"><path d="M7.5 2.5L4 6l3.5 3.5"/></svg>' }),
      h('h3', {}, phase.name, errorIcon(phase.error))),
    h('div', { class: 'detail-meta' },
      h('span', { class: 'status' }, LABELS[status]),
      h('code', {}, phase.file),
      phase.updated_at > 0 && h('small', {}, `Updated ${new Date(phase.updated_at).toLocaleString()}`)),
    phase.error && h('p', { class: 'form-error' }, phase.error),
    phase.description.trim() ? markdown(phase.description, 'description') : h('p', { class: 'muted' }, 'No description.'));
}

// A merged feature has only Done, and its phases no status. Otherwise an invalid phase goes in Blocked, whatever its status.
const columns = () => (state.tab === 'archive' ? ['done'] : STATUSES);
const columnOf = phase => (state.tab === 'archive' ? 'done' : phase.error ? 'blocked' : phase.status);

// `at`: the column the panel grows from; the columns left of it move out to the left, the others to the right.
function renderColumn(status, i, at) {
  const phases = state.feature.phases.filter(p => columnOf(p) === status);
  const shift = i < at ? -at : i > at ? columns().length - 1 - at : 0;
  return h('section', { class: `column ${status}`, style: `--shift: ${shift}` },
    h('div', { class: 'column-head' },
      h('h3', {}, LABELS[status], ' ', h('span', { class: 'count' }, phases.length))),
    phases.map(renderCard));
}

function renderCard(phase) {
  // Like a native button: Enter on keydown, Space on keyup, so the keyup does not land on the panel's focused chevron.
  return h('article', { class: 'card', tabindex: 0, role: 'button', 'data-file': phase.file,
    onclick: () => { if (!getSelection().toString()) showPhase(phase.file); },
    onkeydown: e => { if (e.key === ' ') e.preventDefault(); if (e.key === 'Enter') showPhase(phase.file); },
    onkeyup: e => { if (e.key === ' ') showPhase(phase.file); } },
    h('small', { class: 'file' }, phase.file),
    h('strong', {}, phase.name, errorIcon(phase.error)),
    phase.description.trim() && markdown(phase.description));
}

// --- Wiring ---

$('project-select').addEventListener('change', e => go(projectHash(e.target.value)));
$('repo-dir').addEventListener('click', pickRepoDir);
$('new-project').addEventListener('click', () => openCreate('project'));
$('instructions').addEventListener('click', openInstructions);
$('terminal-command').addEventListener('change', saveTerminalCommand);
$('window-minimize').addEventListener('click', api.minimizeWindow);
$('window-maximize').addEventListener('click', api.toggleMaximizeWindow);
$('window-close').addEventListener('click', api.closeWindow);
async function updateMaximize() {
  const maximized = await api.isWindowMaximized();
  $('window-maximize').classList.toggle('maximized', maximized);
  $('window-maximize').setAttribute('aria-label', maximized ? 'Restore' : 'Maximize');
}
api.onWindowResized(updateMaximize);
updateMaximize();
addEventListener('hashchange', load);
// Pick up hand edits when the window gets focus again.
addEventListener('focus', load);
api.onChange(load);

load();
