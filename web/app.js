import * as api from './api.js';
import { STATUSES, validate } from './shared/rules.js';

const LABELS = { todo: 'To do', inprogress: 'In progress', blocked: 'Blocked', done: 'Done' };

// Form fields per kind, in display order: [key, input type]. required applies to new items only.
const FORMS = {
  project: { fields: [['name', 'text'], ['path', 'text'], ['metadata', 'json']], required: ['name', 'path'], cascade: 'all its features and phases' },
  feature: { fields: [['name', 'text'], ['path', 'text'], ['description', 'textarea'], ['metadata', 'json']], required: ['name', 'path', 'description'], cascade: 'all its phases' },
  phase: { fields: [['name', 'text'], ['description', 'textarea'], ['position', 'number'], ['status', 'status']] },
};

const $ = id => document.getElementById(id);
const dialog = $('dialog');
const form = $('form');

const state = { projects: [], project: null, features: [], feature: null };
let dragging = false;
let moving = 0;
let loadSeq = 0;
let loadedKey = '';
let formContext = null;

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

const hashFor = (pid, fid) => (pid ? `#/projects/${pid}` + (fid ? `/features/${fid}` : '') : '');

function go(pid, fid) {
  const hash = hashFor(pid, fid);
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

// --- Data ---

async function load() {
  const seq = ++loadSeq;
  try {
    const [, pid, fid] = /^#\/projects\/(\d+)(?:\/features\/(\d+))?/.exec(location.hash) ?? [];
    const projects = await api.listProjects();
    const project = projects.find(p => p.id === Number(pid)) ?? projects[0] ?? null;
    const features = project ? await api.listFeatures(project.id) : [];
    const summary = features.find(f => f.id === Number(fid)) ?? features[0];
    const feature = summary ? await api.getFeature(project.id, summary.id) : null;
    if (seq !== loadSeq) return; // a newer load or a move started meanwhile
    const hash = hashFor(project?.id, feature?.id);
    if (location.hash !== hash) history.replaceState(null, '', hash || location.pathname + location.search);
    // Skip the re-render when nothing changed, so polling does not reset text selection.
    const key = JSON.stringify({ projects, project, features, feature });
    if (key === loadedKey) return;
    loadedKey = key;
    Object.assign(state, { projects, project, features, feature });
    render();
  } catch (err) {
    showError(`Load failed: ${err.message}`);
  }
}

async function move(id, status) {
  const phase = state.feature?.phases.find(p => p.id === id);
  if (!phase || phase.status === status) return;
  const old = phase.status;
  phase.status = status;
  loadSeq++; // drop any load already in flight, it may hold the old status
  loadedKey = ''; // state no longer matches the last load
  moving++;
  render();
  try {
    Object.assign(phase, await api.updatePhase(state.project.id, state.feature.id, id, { status }));
  } catch (err) {
    phase.status = old;
    showError(`Move failed: ${err.message}`);
  } finally {
    moving--;
  }
  render();
  retry();
}

// --- Render ---

let projectOptionsKey = '';

function render() {
  const focusKey = document.activeElement?.dataset?.key;
  renderHeader();
  renderSidebar();
  renderMain();
  if (focusKey) document.querySelector(`[data-key="${focusKey}"]`)?.focus();
}

function renderHeader() {
  const select = $('project-select');
  // Rebuild options only when they change, so polling does not close an open dropdown.
  const key = JSON.stringify(state.projects.map(p => [p.id, p.name]));
  if (key !== projectOptionsKey) {
    projectOptionsKey = key;
    select.replaceChildren(...state.projects.map(p => h('option', { value: p.id }, p.name)));
  }
  select.value = state.project?.id ?? '';
  select.disabled = !state.project;
  $('edit-project').hidden = !state.project;
}

function renderSidebar() {
  const { project, features, feature } = state;
  if (!project) return $('sidebar').replaceChildren();
  $('sidebar').replaceChildren(
    h('div', { class: 'sidebar-head' },
      h('h2', {}, 'Features'),
      h('button', { type: 'button', class: 'small', onclick: newFeature }, 'New feature')),
    h('ul', { class: 'features' }, features.map(f => {
      const selected = f.id === feature?.id;
      return h('li', { class: selected ? 'selected' : '' },
        h('a', { href: hashFor(project.id, f.id), 'data-key': `feature-${f.id}` },
          h('strong', {}, f.name), h('small', {}, f.path)),
        selected && h('button', { type: 'button', class: 'small', onclick: editFeature }, 'Edit feature'));
    })),
  );
}

function renderMain() {
  const { project, features, feature } = state;
  if (!project) {
    return $('main').replaceChildren(emptyState('No projects yet.', 'New project', newProject));
  }
  if (!features.length) {
    return $('main').replaceChildren(emptyState('No features in this project.', 'New feature', newFeature));
  }
  $('main').replaceChildren(
    h('div', { class: 'feature-head' },
      h('h2', {}, feature.name),
      h('code', {}, feature.path),
      feature.description && h('p', {}, feature.description)),
    feature.phases.length ? '' : emptyState('No phases yet.', 'New phase', () => newPhase()),
    h('div', { class: 'board' }, STATUSES.map(renderColumn)),
  );
}

function emptyState(text, label, onclick) {
  return h('div', { class: 'empty' }, h('p', {}, text), h('button', { type: 'button', class: 'primary', onclick }, label));
}

function renderColumn(status) {
  const phases = state.feature.phases.filter(p => p.status === status);
  const column = h('section', { class: `column ${status}` },
    h('div', { class: 'column-head' },
      h('h3', {}, LABELS[status], ' ', h('span', { class: 'count' }, phases.length)),
      status === 'todo' && h('button', { type: 'button', class: 'small', onclick: () => newPhase() }, 'New phase')),
    phases.map(renderCard));
  column.addEventListener('dragover', e => {
    e.preventDefault();
    column.classList.add('over');
  });
  column.addEventListener('dragleave', e => {
    if (!column.contains(e.relatedTarget)) column.classList.remove('over');
  });
  column.addEventListener('drop', e => {
    e.preventDefault();
    dragging = false; // the dragged card is re-rendered, so its dragend may never fire
    column.classList.remove('over');
    move(Number(e.dataTransfer.getData('text/plain')), status);
  });
  return column;
}

function renderCard(phase) {
  const open = () => editPhase(phase);
  return h('article', {
    class: 'card',
    tabIndex: 0,
    draggable: true,
    'data-key': `phase-${phase.id}`,
    onclick: open,
    onkeydown: e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); open(); } },
    ondragstart: e => {
      dragging = true;
      e.dataTransfer.setData('text/plain', String(phase.id));
      e.dataTransfer.effectAllowed = 'move';
    },
    ondragend: () => { dragging = false; retry(); },
  },
  h('span', { class: 'position' }, `#${phase.position}`),
  h('strong', {}, phase.name),
  phase.description && h('p', {}, phase.description.split('\n')[0]));
}

// --- Forms ---

function openForm(kind, item, { save, remove, done }) {
  formContext = { kind, item, save, remove, done };
  $('form-title').textContent = `${item ? 'Edit' : 'New'} ${kind}`;
  $('form-error').textContent = '';
  $('form-delete').hidden = !item;
  $('form-fields').replaceChildren(...FORMS[kind].fields.map(([key, type]) => {
    const value = item?.[key];
    let input;
    if (type === 'json') input = h('textarea', { rows: 4, class: 'mono', value: JSON.stringify(value ?? {}, null, 2) });
    else if (type === 'textarea') input = h('textarea', { rows: 4, value: value ?? '' });
    else if (type === 'status') input = h('select', {}, STATUSES.map(s => h('option', { value: s, selected: s === (value ?? 'todo') }, LABELS[s])));
    else if (type === 'number') input = h('input', { type: 'number', step: 1, value: value ?? '', ...(item ? { required: true } : { placeholder: 'auto' }) });
    else input = h('input', { type: 'text', value: value ?? '' });
    input.name = key;
    input.required ||= !item && Boolean(FORMS[kind].required?.includes(key));
    return h('label', {}, h('span', {}, key[0].toUpperCase() + key.slice(1)), input);
  }));
  dialog.showModal();
}

// Builds the request body from the form and runs the shared validation for early feedback.
// On edit, only changed fields are sent, so a save does not undo what an agent changed meanwhile.
function readForm(kind, item) {
  const body = {};
  for (const [key, type] of FORMS[kind].fields) {
    const raw = form.elements[key].value;
    if (type === 'json') {
      try {
        body[key] = JSON.parse(raw.trim() || '{}');
      } catch {
        throw new Error(`${key} is not valid JSON`);
      }
    } else if (type === 'number') {
      if (raw.trim() !== '') body[key] = Number(raw);
    } else {
      body[key] = raw;
    }
  }
  if (item) {
    for (const key of Object.keys(body)) {
      if (JSON.stringify(body[key]) === JSON.stringify(item[key])) delete body[key];
    }
  }
  // Validate after dropping unchanged fields, so old data that breaks a newer rule stays editable.
  const error = validate(kind, body, Boolean(item));
  if (error) throw new Error(error);
  return body;
}

form.addEventListener('submit', async e => {
  e.preventDefault();
  if (formContext.busy) return; // a double click must not create twice
  const { kind, item, save, done } = formContext;
  formContext.busy = true;
  try {
    const saved = await save(readForm(kind, item));
    dialog.close();
    done(saved);
  } catch (err) {
    $('form-error').textContent = err.message;
  } finally {
    formContext.busy = false;
  }
});

$('form-delete').addEventListener('click', async () => {
  const { kind, item, remove, done } = formContext;
  const cascade = FORMS[kind].cascade ? ` and ${FORMS[kind].cascade}` : '';
  if (formContext.busy || !confirm(`Delete ${kind} "${item.name}"${cascade}? This cannot be undone.`)) return;
  formContext.busy = true;
  try {
    await remove();
    dialog.close();
    done(null);
  } catch (err) {
    $('form-error').textContent = err.message;
  } finally {
    formContext.busy = false;
  }
});

$('form-cancel').addEventListener('click', () => dialog.close());

function newProject() {
  openForm('project', null, { save: body => api.createProject(body), done: p => go(p.id) });
}

function editProject() {
  const pid = state.project.id;
  openForm('project', state.project, {
    save: body => api.updateProject(pid, body),
    remove: () => api.deleteProject(pid),
    done: p => (p ? load() : go()),
  });
}

function newFeature() {
  const pid = state.project.id;
  openForm('feature', null, { save: body => api.createFeature(pid, body), done: f => go(pid, f.id) });
  // Fill the path from the name until the user types their own path.
  const base = state.project.path.replace(/(?<=.)\/+$/, '');
  const { name, path } = form.elements;
  let auto = '';
  name.addEventListener('input', () => {
    if (path.value !== auto) return;
    const slug = name.value.normalize('NFKD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');
    path.value = auto = slug ? `${base}-${slug}` : '';
  });
}

function editFeature() {
  const pid = state.project.id;
  const fid = state.feature.id;
  openForm('feature', state.feature, {
    save: body => api.updateFeature(pid, fid, body),
    remove: () => api.deleteFeature(pid, fid),
    done: f => (f ? load() : go(pid)),
  });
}

function newPhase() {
  const pid = state.project.id;
  const fid = state.feature.id;
  openForm('phase', null, { save: body => api.createPhase(pid, fid, body), done: load });
}

function editPhase(phase) {
  const pid = state.project.id;
  const fid = state.feature.id;
  openForm('phase', phase, {
    save: body => api.updatePhase(pid, fid, phase.id, body),
    remove: () => api.deletePhase(pid, fid, phase.id),
    done: load,
  });
}

// --- Wiring ---

$('project-select').addEventListener('change', e => go(Number(e.target.value)));
$('new-project').addEventListener('click', newProject);
$('edit-project').addEventListener('click', editProject);
addEventListener('hashchange', load);

// Refetch so agent changes appear, but never under an open form, a drag or a pending move, or in a hidden tab.
// The server pushes a change event on every write; the timer catches events skipped here or lost while reconnecting.
// A refresh blocked that way is remembered and runs once the block ends.
let missed = false;
const refresh = () => {
  missed = dragging || moving || dialog.open || document.hidden;
  if (!missed) load();
};
const retry = () => { if (missed) refresh(); };
api.onChange(refresh);
dialog.addEventListener('close', retry);
document.addEventListener('visibilitychange', retry);
setInterval(refresh, 5000);
addEventListener('focus', refresh);

load();
