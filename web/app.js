import * as api from './api.js';
import { STATUSES, LABELS, h, markdown, slugify, featureStatus, statusDot, mergeBlocker, foldable } from './shared.js';
import { PROMPT, parseImport } from './import.js';

const $ = id => document.getElementById(id);

// The top rows are the title bar. macOS draws its window buttons over the sidebar's top row, so the brand gets its own row below; other platforms get the app's buttons at the right end of the main bar.
const mac = navigator.userAgent.includes('Mac');
if (mac) {
  document.documentElement.classList.add('mac');
  document.querySelector('.sidebar-top').after(h('div', { class: 'brand-row', 'data-tauri-drag-region': 'deep' }, document.querySelector('.brand')));
}
$('preferences').title = `Preferences (${mac ? '⌘,' : 'Ctrl+,'})`;

const state = { repoDir: null, projects: [], project: null, tab: 'board', main: false, features: [], feature: null, archive: [] };
let loadSeq = 0;
let loadedKey = '';

// A 16px stroke icon from its SVG shapes, decorative next to its label.
const icon = shapes => h('template', { innerHTML: `<svg class="i" viewBox="0 0 16 16" aria-hidden="true">${shapes}</svg>` }).content.firstChild;
const ICONS = {
  backlog: '<rect x="2" y="3" width="3.2" height="10" rx="1"/><rect x="6.4" y="3" width="3.2" height="7" rx="1"/><rect x="10.8" y="3" width="3.2" height="5" rx="1"/>',
  terminal: '<path d="M3 5l3 3-3 3M8 11h5"/>',
  edit: '<path d="M10.5 2.5l3 3L6 13H3v-3z"/>',
  plus: '<path d="M8 3v10M3 8h10"/>',
  remove: '<path d="M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.7 8.5h5.6l.7-8.5"/>',
  merge: '<circle cx="4" cy="3.5" r="1.5"/><circle cx="4" cy="12.5" r="1.5"/><circle cx="12" cy="6.5" r="1.5"/><path d="M4 5v6M12 8c0 2.5-3 3-6.5 3.5"/>',
};

// Valid names need no URL encoding: [A-Za-z0-9._-] only.
const projectHash = name => `#/projects/${name}`;
const featureHash = (project, feature) => `${projectHash(project)}/features/${feature}`;
const mainHash = project => `${projectHash(project)}/main`;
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
    // The shown main terminal gets its Restart button, as on an exit.
    if (feature === '' && state.main && state.project?.name === project) render();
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
  if (show && state.project.terminal_command) queueMicrotask(() => terminalFor(state.project.name, state.feature.name).term.focus());
}

// The exit code itself comes through the output channel, after the last output.
api.onTerminalExit(({ project, feature, id }) => {
  const t = terminals.get(featureKey(project, feature));
  // An earlier process of this feature. A null id: terminal_open has not answered yet for a fast exit.
  if (!t || (t.id !== null && t.id !== id)) return;
  t.running = false;
  t.exited = true;
  // The shown main terminal gets its Restart button.
  if (feature === '' && state.main && state.project?.name === project) render();
});

// The main worktree's terminal is feature `''`. Starts a new process after an exit.
function restartMainTerminal() {
  const t = terminals.get(featureKey(state.project.name, ''));
  if (t) t.exited = false;
  render();
  queueMicrotask(() => terminalFor(state.project.name, '').term.focus());
}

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
    const [, pname, archive, aname, fname, main] = /^#\/projects\/([^/]+)(?:(\/archive)(?:\/([^/]+))?|\/features\/([^/]+)|(\/main))?$/.exec(location.hash) ?? [];
    const next = { repoDir: await api.getRepoDir(), projects: [], project: null, tab: archive ? 'archive' : 'board', main: false, features: [], feature: null, archive: [] };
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
      next.main = !!main && next.project.name === pname;
    }
    if (next.main) {
      hash = mainHash(next.project.name);
    } else if (next.project && next.tab === 'board') {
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

// Resolves to the new path, or undefined when cancelled or failed. onError: where the failure shows.
async function pickRepoDir(onError = showError) {
  try {
    const path = await api.pickFolder();
    if (!path) return;
    await api.setRepoDir(path);
    go();
    return path;
  } catch (err) {
    onError(`Could not set the repos folder: ${message(err)}`);
  }
}

// A folder in the repos folder, with the repos folder's own separator.
function repoPath(folder) {
  const sep = state.repoDir.includes('\\') ? '\\' : '/';
  return `${state.repoDir.replace(/[\\/]+$/, '')}${sep}${folder}`;
}

// The worktree folder a new feature gets.
const worktreePath = (project, name) => repoPath(`${project}-${name}`);
// The project's main worktree.
const mainPath = project => repoPath(project);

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
    h('label', {}, h('span', {}, 'Name'), name,
      !isFeature && h('small', { class: 'hint' }, 'If this folder already exists in the repos folder, Slipway adds it. It must be a git repository on main with everything committed.')),
    path && h('div', { class: 'field' }, h('span', {}, 'Worktree'), path),
    h('label', {}, h('span', {}, isFeature ? 'Description and plan' : 'Description (optional)'), description),
    error,
    h('div', { class: 'actions' },
      h('button', { type: 'button', onclick: () => dialog.close() }, 'Cancel'),
      submit));
  dialog.replaceChildren(form);
  dialog.showModal();
}

// Import project: the prompt for an agent to copy, then a picked .json file checked, previewed and imported.
function openImport() {
  const prompt = h('textarea', { class: 'mono import-prompt', rows: 12, readOnly: true, value: PROMPT, 'aria-label': 'Prompt' });
  const copy = h('button', { type: 'button' }, 'Copy prompt');
  const choose = h('button', { type: 'button' }, 'Choose file…');
  const error = h('p', { class: 'form-error', role: 'alert', hidden: true });
  const preview = h('div', { class: 'field import-preview', hidden: true });
  const submit = h('button', { type: 'submit', class: 'primary', disabled: true }, 'Import');
  const dialog = $('create');
  let plan = null;
  let copyTimer;

  const showErrors = lines => {
    plan = null;
    submit.disabled = true;
    preview.hidden = true;
    error.textContent = lines.join('\n');
    error.hidden = false;
  };

  copy.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(PROMPT);
    } catch {
      prompt.select();
      document.execCommand('copy');
    }
    copy.textContent = 'Copied';
    clearTimeout(copyTimer);
    copyTimer = setTimeout(() => { copy.textContent = 'Copy prompt'; }, 2000);
  });

  choose.addEventListener('click', async () => {
    let text;
    try {
      const path = await api.pickImportFile();
      if (!path) return;
      text = await api.readImportFile(path);
    } catch (err) {
      return showErrors([message(err)]);
    }
    const result = parseImport(text);
    if (result.errors.length) return showErrors(result.errors);
    plan = result.plan;
    error.hidden = true;
    const count = n => `${n} ${n === 1 ? 'phase' : 'phases'}`;
    preview.replaceChildren(h('span', {}, 'Project'), h('code', { class: 'path' }, repoPath(plan.name)),
      h('ul', { class: 'import-features' }, plan.features.map(f => h('li', {},
        h('strong', {}, f.title), h('small', {}, count(f.phases.length)), h('code', {}, worktreePath(plan.name, f.name))))));
    preview.hidden = false;
    submit.disabled = false;
  });

  async function run(e) {
    e.preventDefault();
    if (!plan) return;
    error.hidden = true;
    submit.disabled = true;
    choose.disabled = true;
    try {
      await api.importProject(plan);
      // The user may have dismissed this form and opened another one meanwhile: leave that one alone.
      if (!form.isConnected) return load();
      dialog.close();
      go(projectHash(plan.name));
    } catch (err) {
      if (!form.isConnected) return showError(message(err));
      error.textContent = message(err);
      error.hidden = false;
      submit.disabled = false;
    } finally {
      choose.disabled = false;
    }
  }

  const form = h('form', { class: 'create import', onsubmit: run },
    h('h2', {}, 'Import project'),
    h('p', { class: 'hint' }, 'Give this prompt to your agent with a description of the project, then choose the .json file it writes. Slipway creates the project and its features.'),
    prompt,
    h('div', { class: 'import-buttons' }, copy, choose),
    error,
    preview,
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

// The repos folder (applied at once), the open project's terminal command and a button that restores the agent workflow in its open features.
let preferencesOpening = false;
async function openPreferences() {
  // A second Ctrl+, while the first one still reads would replace its form.
  if (preferencesOpening) return;
  preferencesOpening = true;
  const project = state.project?.name;
  const savedCommand = state.project?.terminal_command ?? '';
  // The repos folder is read again: a load that failed, for example on a folder that is gone, leaves it out of the state.
  const repoDir = await api.getRepoDir().catch(() => state.repoDir).finally(() => { preferencesOpening = false; });
  const dir = h('code', { class: 'path' }, repoDir ?? 'Not set');
  let command = project && h('input', { id: 'terminal-command', name: 'command', autocomplete: 'off', spellcheck: false, value: savedCommand });
  const savedDescription = state.project?.description ?? '';
  let description = project && h('textarea', { id: 'project-description', name: 'description', rows: 6, value: savedDescription });
  const error = h('p', { class: 'form-error', role: 'alert', hidden: true });
  const submit = h('button', { type: 'submit', class: 'primary' }, 'Save');
  const dialog = $('create');
  const showFormError = text => { error.textContent = text; error.hidden = false; };
  const restoreStatus = h('p', { class: 'hint', role: 'status' });
  const restore = project && h('button', { type: 'button', id: 'restore-workflow', onclick: restoreWorkflow }, `Restore agent workflow settings in ${project}`);
  const restoreField = restore && h('div', { class: 'field' }, restore,
    h('small', { class: 'hint' }, 'Replaces an edited AGENTS.md block with the default, imports it from an existing CLAUDE.md, and commits them in each feature'),
    restoreStatus);
  async function restoreWorkflow() {
    error.hidden = true;
    restoreStatus.textContent = '';
    restore.disabled = true;
    try {
      const { restored, errors } = await api.restoreWorkflow(project);
      const done = restored === 1 ? 'Restored and committed in 1 feature' : `Restored and committed in ${restored} features`;
      if (!errors.length) restoreStatus.textContent = restored ? done : 'No open features to restore';
      else showFormError(`${restored ? `${done}. ` : ''}Could not restore or commit in these features:\n${errors.join('\n')}`);
    } catch (err) {
      showFormError(message(err));
    } finally {
      restore.disabled = false;
    }
  }
  async function changeRepoDir() {
    error.hidden = true;
    const path = await pickRepoDir(showFormError);
    if (!path) return;
    dir.textContent = path;
    // The open project may not be in the new folder: its command and description fields and restore button go.
    command?.closest('label').remove();
    command = null;
    description?.closest('label').remove();
    description = null;
    restoreField?.remove();
  }

  async function save(e) {
    e.preventDefault();
    error.hidden = true;
    submit.disabled = true;
    const commandChanged = command && command.value !== savedCommand;
    const descriptionChanged = description && description.value !== savedDescription;
    // Set once something may have been saved: a later failure still reloads, so the app shows what is on disk.
    let saved = false;
    try {
      if (commandChanged) await api.setTerminalCommand(project, command.value);
      saved = commandChanged;
      if (descriptionChanged) {
        saved = true;
        await api.setProjectDescription(project, description.value);
      }
      if (form.isConnected) dialog.close();
      if (descriptionChanged && !commandChanged) await load();
      if (commandChanged) {
        await load();
        // From Set terminal command: the terminal now runs, so typing goes to it.
        const shown = state.main ? '' : state.feature && terminalShown.has(featureKey(project, state.feature.name)) ? state.feature.name : null;
        if (shown !== null && state.project?.terminal_command) {
          queueMicrotask(() => terminals.get(featureKey(project, shown))?.term.focus());
        }
      }
    } catch (err) {
      if (saved) await load().catch(() => {});
      if (!form.isConnected) return showError(message(err));
      error.textContent = message(err);
      error.hidden = false;
    } finally {
      submit.disabled = false;
    }
  }

  const form = h('form', { class: 'create preferences', onsubmit: save },
    h('h2', {}, 'Preferences'),
    h('div', { class: 'field' }, h('span', {}, 'Repos folder'),
      h('div', { class: 'repo-row' }, dir,
        h('button', { type: 'button', id: 'repo-dir', onclick: changeRepoDir }, 'Change'))),
    command && h('label', {}, h('span', {}, `Terminal command for ${project}`), command,
      h('small', { class: 'hint' }, 'Runs in the feature\'s worktree or the main worktree, for example ', h('code', {}, 'claude'), ', ', h('code', {}, 'codex'), ' or ', h('code', {}, 'agy'))),
    description && h('label', {}, h('span', {}, `Description of ${project}`), description),
    restoreField,
    error,
    h('div', { class: 'actions' },
      h('button', { type: 'button', onclick: () => dialog.close() }, 'Cancel'),
      submit));
  dialog.replaceChildren(form);
  dialog.showModal();
}

// Pairing QR code and paired phones. On phone_paired while it shows: refreshes the list and replaces the used QR code.
let phonePaired = () => {};

async function openPhone() {
  const dialog = $('create');
  const qr = h('div', { class: 'qr' });
  const url = h('code', { class: 'path' });
  const validity = h('small', { class: 'muted' });
  const error = h('p', { class: 'form-error', role: 'alert', hidden: true });
  const devices = h('ul', { class: 'devices' });
  const form = h('form', { class: 'create phone', method: 'dialog' },
    h('h2', {}, 'Phone'),
    h('div', { class: 'pairing' }, qr,
      h('div', {},
        h('p', {}, 'Scan with the phone camera, install the app, then scan again from the app.'),
        url, validity)),
    error,
    h('h3', {}, 'Paired phones'),
    devices,
    h('div', { class: 'actions' }, h('button', { type: 'submit' }, 'Close')));
  const shown = () => form.isConnected && dialog.open;
  const fail = err => {
    error.textContent = message(err);
    error.hidden = false;
  };

  let expires = 0;
  async function pair() {
    expires = Infinity;
    try {
      const pairing = await api.phonePair();
      qr.innerHTML = pairing.svg;
      url.textContent = pairing.url;
      expires = Date.now() + pairing.ttl * 1000;
      error.hidden = true;
    } catch (err) {
      // No retry until the next open: the error stays up.
      qr.replaceChildren();
      url.textContent = validity.textContent = '';
      fail(err);
    }
  }
  // A new QR code replaces an expired one while the dialog is open.
  const timer = setInterval(() => {
    if (!shown()) return clearInterval(timer);
    const left = Math.ceil((expires - Date.now()) / 1000);
    if (left <= 0) return pair();
    if (Number.isFinite(left)) validity.textContent = `Valid for ${Math.floor(left / 60)}:${String(left % 60).padStart(2, '0')}`;
  }, 1000);

  phonePaired = () => {
    expires = 0;
    refreshDevices();
  };
  async function refreshDevices() {
    if (!shown()) return;
    try {
      const list = await api.listDevices();
      devices.replaceChildren(...(list.length ? list.map(renderDevice) : [h('li', { class: 'muted' }, 'None yet.')]));
    } catch (err) {
      fail(err);
    }
  }
  function renderDevice(device) {
    const li = h('li', { 'data-id': device.id });
    const ask = () => li.replaceChildren(h('span', {}, `Unpair ${device.name}?`),
      h('button', { type: 'button', class: 'danger', onclick: unpair }, 'Unpair'),
      h('button', { type: 'button', onclick: show }, 'Cancel'));
    const show = () => li.replaceChildren(
      h('span', {}, h('strong', {}, device.name), ' ', h('small', { class: 'muted' }, `Paired ${new Date(device.paired_at * 1000).toLocaleString()}`)),
      h('button', { type: 'button', class: 'unpair', onclick: ask }, 'Unpair'));
    async function unpair() {
      try {
        await api.unpairDevice(device.id);
      } catch (err) {
        fail(err);
      }
      refreshDevices();
    }
    show();
    return li;
  }

  dialog.replaceChildren(form);
  dialog.showModal();
  refreshDevices();
  pair();
}

// The Merge and Remove dialogs: both end the open feature and its terminal.
// `partial` starts the error of a step that failed after the feature was already gone.
function openEndFeature({ verb, text, danger, call, partial, done }) {
  const { project, feature } = state;
  const error = h('p', { class: 'form-error', role: 'alert', hidden: true });
  const submit = h('button', { type: 'submit', class: danger ? 'primary danger' : 'primary' }, verb);
  const dialog = $('create');

  async function end(e) {
    e.preventDefault();
    error.hidden = true;
    submit.disabled = true;
    // Escape closes the dialog but keeps the form in it.
    const shown = () => form.isConnected && dialog.open;
    // The backend killed the feature's terminal process. Not disposed: its last output may still come.
    const forgetTerminal = () => {
      const key = featureKey(project.name, feature.name);
      terminals.delete(key);
      terminalShown.delete(key);
    };
    try {
      await call(project.name, feature.name);
      forgetTerminal();
      if (!shown()) return load();
      dialog.close();
      go(done(project.name, feature.name));
    } catch (err) {
      if (message(err).startsWith(partial)) {
        // The feature is gone: leave it, so the dialog cannot be submitted again.
        forgetTerminal();
        if (!shown()) load();
        else {
          dialog.close();
          go(done(project.name, feature.name));
        }
        return showError(message(err));
      }
      if (!shown()) return showError(message(err));
      // Git's stderr, for example uncommitted changes or a conflict.
      error.textContent = message(err);
      error.hidden = false;
    } finally {
      submit.disabled = false;
    }
  }

  const form = h('form', { class: 'create merge', onsubmit: end },
    h('h2', {}, `${verb} ${feature.title}`),
    h('p', {}, text(feature)),
    h('code', { class: 'path' }, feature.path),
    error,
    h('div', { class: 'actions' },
      h('button', { type: 'button', onclick: () => dialog.close() }, 'Cancel'),
      submit));
  dialog.replaceChildren(form);
  dialog.showModal();
}

function openMerge() {
  openEndFeature({
    verb: 'Merge',
    text: f => `Squash merge ${f.title} into main as one commit and remove its worktree and branch?`,
    call: api.mergeFeature,
    partial: 'merged, but',
    done: archiveHash,
  });
}

// The Backlog tab selects the next open feature.
function openRemove() {
  openEndFeature({
    verb: 'Remove',
    text: f => `Delete the worktree and the branch ${f.name} of ${f.title}? Uncommitted changes and commits not merged into main are lost.`,
    danger: true,
    call: api.removeFeature,
    partial: 'removed, but',
    done: projectHash,
  });
}

// --- Render ---

let projectOptionsKey = '';
// The feature the last render showed, so a focused button is restored only on the same feature.
let renderedKey = '';
const viewKey = () => (state.project && state.main ? `main:${state.project.name}` : state.project && state.feature ? phaseKey() : '');

function render() {
  // A re-render moves the terminal element, which drops its focus: give it back.
  const focused = document.activeElement;
  const sameView = renderedKey === viewKey();
  renderedKey = viewKey();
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
  } else if (focused?.id && sameView) {
    // A rebuilt button, such as the view switch or New feature.
    $(focused.id)?.focus();
  }
  // Opening the main view, from the sidebar or a reload: typing goes to its terminal.
  if (state.main && !sameView && state.project.terminal_command) {
    queueMicrotask(() => terminalFor(state.project.name, '').term.focus());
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
  $('new-project').hidden = !state.repoDir;
  $('import-project').hidden = !state.repoDir;
  $('phone').hidden = !state.repoDir;
}

function errorIcon(error) {
  return error && h('span', { class: 'error-icon', role: 'img', title: error, 'aria-label': `Error: ${error}` }, '!');
}

function renderSidebar() {
  const { project, tab, features, archive, feature } = state;
  if (!project) return $('sidebar-body').replaceChildren();
  const archived = tab === 'archive';
  // Merged features all live in main, so the phase count tells them apart better than the path.
  const item = (f, href, detail) => h('li', { class: f.name === feature?.name ? 'selected' : '' },
    h('a', { href }, !archived && statusDot(featureStatus(f)), h('strong', {}, f.title, errorIcon(f.error)), h('small', { title: detail }, detail)));
  $('sidebar-body').replaceChildren(
    h('nav', { class: 'sidebar-tabs' },
      h('a', { href: projectHash(project.name), class: archived ? '' : 'selected', ...(!archived && { 'aria-current': 'page' }) }, 'Backlog'),
      h('a', { href: archiveHash(project.name), class: archived ? 'selected' : '', ...(archived && { 'aria-current': 'page' }) }, 'Archive')),
    ...(archived ? [] : [
      h('button', { type: 'button', id: 'main-worktree', class: 'primary', title: mainPath(project.name), ...(state.main && { 'aria-current': 'page' }), onclick: () => go(mainHash(project.name)) },
        icon(ICONS.terminal), 'Main worktree'),
      h('button', { type: 'button', id: 'new-feature', class: 'primary', onclick: () => openCreate('feature') }, icon(ICONS.plus), 'New feature'),
      h('h2', { class: 'sidebar-label' }, 'Features')]),
    h('ul', { class: 'features' }, archived
      ? archive.map(f => item(f, archiveHash(project.name, f.name), `${f.phases.length} ${f.phases.length === 1 ? 'phase' : 'phases'}`))
      : features.map(f => item(f, featureHash(project.name, f.name), f.path))),
  );
}

function renderMain() {
  const { repoDir, project } = state;
  $('main-title').replaceChildren();
  if (!repoDir) {
    return $('content').replaceChildren(h('div', { class: 'empty' },
      h('p', {}, 'Pick the folder that holds your project repos and feature worktrees.'),
      h('button', { type: 'button', class: 'primary', onclick: pickRepoDir }, 'Choose repos folder')));
  }
  if (!project) {
    return $('content').replaceChildren(h('div', { class: 'empty' }, h('p', {}, `No projects in ${repoDir}.`),
      h('div', { class: 'import-buttons' },
        h('button', { type: 'button', class: 'primary', onclick: () => openCreate('project') }, 'New project'),
        h('button', { type: 'button', onclick: openImport }, 'Import project'))));
  }
  $('content').replaceChildren(...(state.main ? renderMainTerminal() : renderBoard()));
}

function renderBoard() {
  const { project, feature, tab } = state;
  const archived = tab === 'archive';
  if (!feature) return [h('div', { class: 'empty' }, h('p', {}, archived ? 'No merged features yet.' : 'No open features in this project.'))];
  // A merged feature is read-only and has no worktree to run a terminal in.
  const terminal = !archived && terminalShown.has(featureKey(project.name, feature.name));
  $('main-title').replaceChildren(
    h('h2', { title: feature.title }, feature.title, errorIcon(feature.error)),
    !archived ? h('div', { class: 'view-switch', role: 'group' },
      h('button', { type: 'button', id: 'show-backlog', class: terminal ? '' : 'selected', 'aria-pressed': !terminal, onclick: () => showTerminal(false) }, icon(ICONS.backlog), 'Backlog'),
      h('button', { type: 'button', id: 'show-terminal', class: terminal ? 'selected' : '', 'aria-pressed': terminal, onclick: () => showTerminal(true) }, icon(ICONS.terminal), 'Terminal')) : '');
  const head = h('div', { class: 'feature-head' },
    h('code', {}, feature.path),
    !terminal && feature.description && renderDescription(project.name, feature.name, feature.description),
    !terminal && !archived && h('div', { class: 'feature-actions' },
      h('button', { type: 'button', id: 'edit-description', onclick: openEditDescription }, icon(ICONS.edit), 'Edit description'),
      h('button', { type: 'button', id: 'merge-feature', onclick: openMerge, disabled: !!mergeBlocker(feature), title: mergeBlocker(feature) ?? '' }, icon(ICONS.merge), 'Merge'),
      h('button', { type: 'button', id: 'remove-feature', onclick: openRemove }, icon(ICONS.remove), 'Remove')));
  if (terminal && !project.terminal_command) return [head, noTerminalCommand(project)];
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

function noTerminalCommand(project) {
  return h('div', { class: 'empty' },
    h('p', {}, 'No terminal command for ', h('code', {}, project.name), '.'),
    h('button', { type: 'button', id: 'set-terminal-command', class: 'primary', onclick: () => openPreferences().then(() => $('terminal-command')?.focus()) }, 'Set terminal command'));
}

// The main worktree: no feature, so no board, only its terminal.
function renderMainTerminal() {
  const { project } = state;
  const t = terminals.get(featureKey(project.name, ''));
  $('main-title').replaceChildren(
    h('h2', {}, 'Main worktree'),
    t?.exited ? h('button', { type: 'button', id: 'restart-terminal', onclick: restartMainTerminal }, icon(ICONS.terminal), 'Restart') : '');
  const head = h('div', { class: 'feature-head' }, h('code', {}, mainPath(project.name)));
  if (!project.terminal_command) return [head, noTerminalCommand(project)];
  queueMicrotask(() => attachTerminal(project.name, ''));
  return [head, terminalFor(project.name, '').el];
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
  const expanded = descriptionShown.get(key) ?? !!state.feature.description_expanded;
  return foldable(markdown(text, 'feature-description'), expanded, e => {
    descriptionShown.set(key, e);
    if (state.tab === 'board') saveView(api.setDescriptionExpanded(projectName, featureName, e));
  });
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
$('new-project').addEventListener('click', () => openCreate('project'));
$('import-project').addEventListener('click', openImport);
$('preferences').addEventListener('click', () => openPreferences());
// Capture phase: the focused terminal would take the key otherwise.
addEventListener('keydown', e => {
  if (e.key !== ',' || !(mac ? e.metaKey : e.ctrlKey) || $('create').open) return;
  e.preventDefault();
  e.stopPropagation();
  openPreferences();
}, true);
$('phone').addEventListener('click', openPhone);
function showKeepAwake(on) {
  $('keep-awake').setAttribute('aria-pressed', on);
  $('keep-awake').title = `Keep awake: ${on ? 'on' : 'off'}\nKeeps the computer from sleeping while Slipway runs`;
}
$('keep-awake').addEventListener('click', async () => {
  const button = $('keep-awake');
  const on = button.getAttribute('aria-pressed') !== 'true';
  button.disabled = true;
  try {
    await api.setKeepAwake(on);
    showKeepAwake(on);
  } catch (err) {
    showError(message(err));
  } finally {
    button.disabled = false;
  }
});
showKeepAwake(false);
api.getKeepAwake().then(showKeepAwake, err => showError(message(err)));
api.onPhonePaired(() => phonePaired());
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
