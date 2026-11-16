import * as api from './api.js';

const STATUSES = ['todo', 'inprogress', 'blocked', 'done'];
const LABELS = { todo: 'To do', inprogress: 'In progress', blocked: 'Blocked', done: 'Done' };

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

// Valid names need no URL encoding: [A-Za-z0-9._-] only.
const projectHash = name => `#/projects/${name}`;
const featureHash = (project, feature) => `${projectHash(project)}/features/${feature}`;
const archiveHash = project => `${projectHash(project)}/archive`;

function go(hash = '') {
  if (location.hash === hash) load();
  else location.hash = hash;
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
    const [, pname, archive, fname] = /^#\/projects\/([^/]+)(?:\/(archive)|\/features\/([^/]+))?$/.exec(location.hash) ?? [];
    const next = { repoDir: await api.getRepoDir(), projects: [], project: null, tab: archive ? 'archive' : 'board', features: [], feature: null, archive: [] };
    if (next.repoDir) {
      next.projects = await api.listProjects();
      next.project = next.projects.find(p => p.name === pname) ?? next.projects[0] ?? null;
    }
    let hash = '';
    if (next.project && next.tab === 'archive') {
      next.archive = await api.getArchive(next.project.name);
      hash = archiveHash(next.project.name);
    } else if (next.project) {
      next.features = await api.listFeatures(next.project.name);
      // A feature name from the hash counts only in the project it was linked from.
      const summary = (next.project.name === pname && next.features.find(f => f.name === fname)) || next.features[0];
      next.feature = summary ? await api.getFeature(next.project.name, summary.name) : null;
      hash = next.feature ? featureHash(next.project.name, next.feature.name) : projectHash(next.project.name);
    }
    if (seq !== loadSeq) return; // a newer load started meanwhile
    if (location.hash !== hash) history.replaceState(null, '', hash || location.pathname + location.search);
    // Skip the re-render when nothing changed, so a refresh does not reset text selection or scroll.
    const key = JSON.stringify(next);
    if (key === loadedKey) return;
    loadedKey = key;
    Object.assign(state, next);
    render();
  } catch (err) {
    showError(`Load failed: ${message(err)}`);
  }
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

// One form for a new project and a new feature; the feature form also shows the new worktree path.
function openCreate(kind) {
  const project = state.project?.name;
  const isFeature = kind === 'feature';
  const name = h('input', { name: 'name', required: true, pattern: '[A-Za-z0-9][A-Za-z0-9._\\-]*', autocomplete: 'off', spellcheck: false });
  const description = h('textarea', { name: 'description', rows: 6, required: isFeature });
  const path = isFeature && h('code', { class: 'path' });
  const updatePath = () => { if (path) path.textContent = worktreePath(project, name.value || '<name>'); };
  name.addEventListener('input', updatePath);
  updatePath();
  const error = h('p', { class: 'form-error', role: 'alert', hidden: true });
  const submit = h('button', { type: 'submit', class: 'primary' }, 'Create');
  const dialog = $('create');

  async function create(e) {
    e.preventDefault();
    error.hidden = true;
    submit.disabled = true;
    try {
      if (isFeature) await api.createFeature(project, name.value, description.value);
      else await api.createProject(name.value, description.value);
      // The user may have dismissed this form and opened another one meanwhile: leave that one alone.
      if (!form.isConnected) return load();
      dialog.close();
      go(isFeature ? featureHash(project, name.value) : projectHash(name.value));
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

// --- Render ---

let projectOptionsKey = '';

function render() {
  renderHeader();
  renderSidebar();
  renderMain();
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
  $('repo-dir').title = state.repoDir ?? '';
}

function errorIcon(error) {
  return error && h('span', { class: 'error-icon', role: 'img', title: error, 'aria-label': `Error: ${error}` }, '!');
}

function renderSidebar() {
  const { project, tab, features, feature } = state;
  $('sidebar').hidden = !project || tab !== 'board';
  if ($('sidebar').hidden) return $('sidebar').replaceChildren();
  $('sidebar').replaceChildren(
    h('div', { class: 'sidebar-head' }, h('h2', {}, 'Features'),
      h('button', { type: 'button', id: 'new-feature', onclick: () => openCreate('feature') }, 'New feature')),
    h('ul', { class: 'features' }, features.map(f => h('li', { class: f.name === feature?.name ? 'selected' : '' },
      h('a', { href: featureHash(project.name, f.name) },
        h('strong', {}, f.name, errorIcon(f.error)), h('small', {}, f.path))))),
  );
}

function renderMain() {
  const { repoDir, project, tab } = state;
  if (!repoDir) {
    return $('main').replaceChildren(h('div', { class: 'empty' },
      h('p', {}, 'Pick the folder that holds your project repos and feature worktrees.'),
      h('button', { type: 'button', class: 'primary', onclick: pickRepoDir }, 'Choose repos folder')));
  }
  if (!project) {
    return $('main').replaceChildren(h('div', { class: 'empty' }, h('p', {}, `No projects in ${repoDir}.`)));
  }
  $('main').replaceChildren(
    h('nav', { class: 'tabs' },
      h('a', { href: projectHash(project.name), class: tab === 'board' ? 'selected' : '' }, 'Board'),
      h('a', { href: archiveHash(project.name), class: tab === 'archive' ? 'selected' : '' }, 'Archive')),
    ...(tab === 'archive' ? renderArchive() : renderBoard()),
  );
}

function renderBoard() {
  const { feature } = state;
  if (!feature) return [h('div', { class: 'empty' }, h('p', {}, 'No open features in this project.'))];
  return [
    h('div', { class: 'feature-head' },
      h('h2', {}, feature.name, errorIcon(feature.error)),
      h('code', {}, feature.path),
      feature.description && h('p', {}, feature.description)),
    feature.phases.length ? '' : h('div', { class: 'empty' }, h('p', {}, 'No phases yet.')),
    h('div', { class: 'board' }, STATUSES.map(renderColumn)),
  ];
}

// An invalid phase goes in Blocked, whatever its status.
const columnOf = phase => (phase.error ? 'blocked' : phase.status);

function renderColumn(status) {
  const phases = state.feature.phases.filter(p => columnOf(p) === status);
  return h('section', { class: `column ${status}` },
    h('div', { class: 'column-head' },
      h('h3', {}, LABELS[status], ' ', h('span', { class: 'count' }, phases.length))),
    phases.map(renderCard));
}

const firstLine = text => text.trim().split('\n')[0];

function renderCard(phase) {
  return h('article', { class: 'card' },
    h('small', { class: 'file' }, phase.file),
    h('strong', {}, phase.name, errorIcon(phase.error)),
    phase.description.trim() && h('p', {}, firstLine(phase.description)));
}

function renderArchive() {
  const { archive } = state;
  if (!archive.length) return [h('div', { class: 'empty' }, h('p', {}, 'No merged features yet.'))];
  return [h('div', { class: 'archive' }, archive.map(f => h('details', { class: 'archived' },
    h('summary', {}, h('strong', {}, f.name, errorIcon(f.error)), h('span', { class: 'count' }, f.phases.length)),
    f.description && h('p', { class: 'description' }, f.description),
    h('ol', { class: 'phases' }, f.phases.map(p => h('li', {},
      h('strong', {}, p.name, errorIcon(p.error)),
      p.description.trim() && h('p', {}, firstLine(p.description))))))))];
}

// --- Wiring ---

$('project-select').addEventListener('change', e => go(projectHash(e.target.value)));
$('repo-dir').addEventListener('click', pickRepoDir);
$('new-project').addEventListener('click', () => openCreate('project'));
addEventListener('hashchange', load);
// Pick up hand edits when the window gets focus again.
addEventListener('focus', load);
api.onChange(load);

load();
