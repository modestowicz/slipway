import * as api from './api.js';
import { STATUSES, LABELS, h, markdown, slugify, featureStatus, statusDot, mergeBlocker, foldable } from '../web/shared.js';
import { parseRoute, projectHash, featureHash, phaseHash, pairTicket, defaultName } from './route.js';

const $ = id => document.getElementById(id);
const main = $('main');
// Commands reject with a string, browser APIs with an Error.
const message = err => (err instanceof Error ? err.message : String(err));
const standalone = matchMedia('(display-mode: standalone)').matches || navigator.standalone === true;
const ios = /iPhone|iPad|iPod/.test(navigator.userAgent);

let paired = false;
// Install screen skipped with "Use in this browser".
let inBrowser = false;
// The Android install prompt, kept until the Install button uses it.
let installPrompt = null;

function go(hash) {
  if (location.hash === hash) load();
  else location.hash = hash;
}

let errorTimer;
function showError(text) {
  $('error').textContent = text;
  $('error').hidden = false;
  clearTimeout(errorTimer);
  errorTimer = setTimeout(() => { $('error').hidden = true; }, 6000);
}

function showBanner(text) {
  $('banner').textContent = text ?? '';
  $('banner').hidden = !text;
}

// --- Connection ---

const BACKOFF = [1, 2, 5, 10];
let retries = 0;
let retryTimer;
let connecting = false;
// Set by a protocol version error: retrying does not help.
let outdated = false;
// A connect failed since the last connection, for the offline screen.
let offlineFailed = false;

async function connect() {
  clearTimeout(retryTimer);
  if (!paired || connecting || outdated || api.isConnected()) return;
  connecting = true;
  offlineState();
  try {
    await api.connect();
    retries = 0;
    offlineFailed = false;
    showBanner(null);
    load();
  } catch (reason) {
    // Awaited, so a refused hello renders setup before the splash hides.
    await closed(reason);
  } finally {
    connecting = false;
    offlineState();
    hideSplash();
  }
}

// The splash in index.html stays until the first connect attempt ends or the setup screen shows.
function hideSplash() {
  const splash = document.getElementById('splash');
  if (!splash || splash.classList.contains('hide')) return;
  splash.classList.add('hide');
  // No transition under reduced motion: remove at once.
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) splash.remove();
  else setTimeout(() => splash.remove(), 150);
}

async function closed(reason) {
  reason = message(reason);
  if (api.isConnected()) return;
  // The desktop refused the hello ("This phone is not paired: …") or the phone was unpaired while connected.
  if (/not paired|^unpaired$/.test(reason)) {
    await api.unpair();
    paired = false;
    showBanner(null);
    pairError = reason === 'unpaired' ? 'This phone was unpaired on the desktop.' : reason;
    return load();
  }
  offlineFailed = true;
  offlineState();
  if (/protocol version/.test(reason)) {
    outdated = true;
    return showBanner('Update Slipway on your computer, then reload this app.');
  }
  showBanner('Can\'t reach your computer. Trying again…');
  retryTimer = setTimeout(connect, BACKOFF[Math.min(retries++, BACKOFF.length - 1)] * 1000);
  // The open screen shows its last data; the terminal reattaches once connected again.
  if (term) {
    term.handle = null;
    term.note.textContent = 'Offline';
  }
}
api.onClose(closed);

// --- Data ---

let loadSeq = 0;
// `<hash>\n<data>` of the screen shown, so a change event that changes nothing does not reset scroll or a form.
// `none` when no hash's screen is shown: not `''`, which is the start URL's hash and would match it.
let shownKey = 'none';

async function load() {
  const seq = ++loadSeq;
  // Only the skeleton of the screen still asked for is busy.
  if (shownKey.split('\n')[0] !== location.hash) main.removeAttribute('aria-busy');
  if (!paired || pairTicket(location.hash)) {
    // Rebuilt only when it changes, so a change event does not stop a scan, clear the form or pair again.
    const key = `setup:${paired}:${inBrowser}:${!!installPrompt}:${location.hash}`;
    if (shownKey !== key) {
      stopScan();
      renderSetup();
      shownKey = key;
    }
    return;
  }
  stopScan();
  const route = parseRoute(location.hash);
  if (route.view !== 'terminal') closeTerminal();
  if (route.view === 'terminal') return renderTerminal(route);
  if (route.view === 'new') {
    if (shownKey !== `${location.hash}\n`) renderNew(route);
    shownKey = `${location.hash}\n`;
    return;
  }
  // Forms: loaded once on entry and not rebuilt by change events or a lost connection, so typing is not lost.
  const form = route.view === 'edit' || route.view === 'merge' || route.view === 'remove';
  if (form && shownKey === `${location.hash}\n`) return;
  if (!api.isConnected()) {
    // Another screen's content stays up only for its own hash.
    if (shownKey.split('\n')[0] !== location.hash && shownKey !== `offline:${location.hash}`) {
      renderOffline();
      // Not the hash's own key: once connected, the skeleton replaces this.
      shownKey = `offline:${location.hash}`;
    }
    return;
  }
  if (form) {
    shownKey = `${location.hash}\n`;
    return FORMS[route.view](route);
  }
  // A new screen shows at once, with a skeleton until its data comes; a change event updates it in place.
  if (shownKey.split('\n')[0] !== location.hash) {
    render(SKELETONS[route.view](route));
    main.setAttribute('aria-busy', 'true');
    shownKey = `${location.hash}\n`;
  }
  try {
    const data = await fetchData(route);
    if (seq !== loadSeq) return; // a newer load started meanwhile
    const key = `${location.hash}\n${JSON.stringify(data)}`;
    if (key === shownKey) return;
    shownKey = key;
    render(SCREENS[route.view](route, data));
  } catch (err) {
    if (seq !== loadSeq) return;
    showError(`Load failed: ${message(err)}`);
    // A skeleton left up would shimmer forever.
    if (main.querySelector('.skeletons')) {
      main.querySelectorAll('.skeletons').forEach(el => el.remove());
      main.removeAttribute('aria-busy');
      main.append(h('p', { class: 'empty' }, `Could not load: ${message(err)}`));
    }
  }
}

// Paired, not connected, and no data of this hash yet: what is going on and what to check.
// Plain text, styled like a feature description; the banner says that it keeps trying.
function renderOffline() {
  render([
    top(logo(), '', 'Slipway'),
    h('div', { class: 'markdown' },
      h('h2', { id: 'offline-state', role: 'status' }),
      h('p', { id: 'offline-intro' }),
      h('ul', { id: 'offline-hints' },
        h('li', {}, 'Slipway is open on your computer.'),
        h('li', {}, 'Your computer is awake and online. Turn on ', h('b', {}, 'Keep awake'), ' in Slipway so it doesn\'t go to sleep.'),
        h('li', {}, 'Your phone is online.'))),
  ]);
  offlineState();
}

// Updates the offline screen in place, if shown, from `offlineFailed` and `outdated`.
function offlineState() {
  const state = $('offline-state');
  if (!state) return;
  if (outdated) {
    state.textContent = 'Slipway needs an update';
    $('offline-intro').textContent = 'The app on your phone and Slipway on your computer are different versions. Update Slipway on your computer, then reload this app.';
  } else {
    // Stays up through the automatic retries once one try failed.
    state.textContent = offlineFailed ? 'Can\'t reach your computer' : 'Connecting to your computer…';
    $('offline-intro').textContent = offlineFailed ? 'Please check that:' : 'If this takes a while, check that:';
  }
  // The computer was reached: the hints do not help.
  $('offline-hints').hidden = outdated;
}

function render(children) {
  main.removeAttribute('aria-busy');
  main.replaceChildren(...children.flat().filter(c => c != null && c !== false && c !== ''));
  scrollTo(0, 0);
}

async function fetchData({ view, project, archived, feature }) {
  if (view === 'projects') return api.listProjects();
  if (view === 'features') return archived ? api.getArchive(project) : api.listFeatures(project);
  if (archived) {
    const found = (await api.getArchive(project)).find(f => f.name === feature);
    if (!found) throw `feature not found: ${feature}`;
    return { feature: found };
  }
  const [projects, found] = await Promise.all([api.listProjects(), api.getFeature(project, feature)]);
  return { feature: found, command: projects.find(p => p.name === project)?.terminal_command ?? null };
}

// --- Screens ---

const CHEVRON = '<svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 18l-6-6 6-6"/></svg>';

// `back`: the parent's hash, shown as a round back button, or an element to lead with (the Projects logo).
const top = (back, backLabel, title, ...extra) => h('header', { class: 'top' },
  typeof back === 'string' ? h('a', { class: 'back', href: back, 'aria-label': `Back to ${backLabel}`, innerHTML: CHEVRON }) : back,
  h('h1', {}, title), ...extra);
const logo = () => h('img', { class: 'logo', src: '../web/icon.svg', alt: '', width: 32, height: 32 });

const tabs = (project, archived) => h('nav', { class: 'tabs' },
  h('a', { href: projectHash(project), class: archived ? '' : 'selected' }, 'Backlog'),
  h('a', { href: projectHash(project, true), class: archived ? 'selected' : '' }, 'Archive'));
const newButton = project => h('a', { class: 'button primary new', href: `${projectHash(project)}/new` }, 'New feature');

// Titles from loaded data, so a screen opened from a list shows its title at once, not the folder or file name.
// Keys: `<project>/<feature>` and `<project>/<feature>/<phase file>`.
const titles = new Map();
const known = (key, title) => (titles.set(key, title), title);
// `<archived|open>:<project>/<feature>` to the description's expanded state toggled in this session; missing is collapsed.
// The desktop's saved state is not used: the phone keeps its own until the app reloads.
const descriptionShown = new Map();

const titleOf = key => titles.get(key) ?? h('span', { class: 'skeleton title', 'aria-hidden': 'true' });

// Placeholders, n of a kind (`row`, `line`, `block`), for a screen whose data has not come yet.
const skeleton = (kind, n = 1) => h('div', { class: 'skeletons', 'aria-hidden': 'true' },
  Array.from({ length: n }, () => h('div', { class: `skeleton ${kind}` })));

// Built from what the route knows: the title and back link of the screen to come.
const SKELETONS = {
  projects: () => [top(logo(), '', 'Projects'), skeleton('row', 3)],
  features: ({ project, archived }) => [top('#/', 'Projects', project), tabs(project, archived), !archived && newButton(project), skeleton('row', 4)],
  feature: ({ project, archived, feature }) => [top(projectHash(project, archived), project, titleOf(`${project}/${feature}`)), skeleton('line', 3), skeleton('block', 3)],
  phase: ({ project, archived, feature, phase }) => [top(featureHash(project, feature, archived), titles.get(`${project}/${feature}`) ?? feature, titleOf(`${project}/${feature}/${phase}`)), skeleton('line meta'), skeleton('line', 5)],
};

const SCREENS = {
  projects: (_, projects) => [
    top(logo(), '', 'Projects'),
    projects.length
      ? h('ul', { class: 'list' }, projects.map(p => h('li', {}, h('a', { href: projectHash(p.name) },
        h('strong', {}, p.name), p.description.trim() && h('small', {}, p.description.trim().split('\n')[0])))))
      : h('p', { class: 'empty' }, 'No projects in the desktop\'s repos folder.'),
  ],

  features: ({ project, archived }, features) => [
    top('#/', 'Projects', project),
    tabs(project, archived),
    !archived && newButton(project),
    features.length
      ? h('ul', { class: 'list' }, features.map(f => h('li', {}, h('a', { href: featureHash(project, f.name, archived) },
        !archived && statusDot(featureStatus(f)),
        h('strong', {}, known(`${project}/${f.name}`, f.title), errorIcon(f.error)),
        h('small', {}, archived ? `${f.phases.length} ${f.phases.length === 1 ? 'phase' : 'phases'}` : f.name)))))
      : h('p', { class: 'empty' }, archived ? 'No merged features yet.' : 'No open features in this project.'),
  ],

  feature: ({ project, archived }, { feature, command }) => {
    // A merged feature is done as a whole; otherwise an invalid phase counts as blocked, as on the desktop.
    const groupOf = p => (archived ? 'done' : p.error ? 'blocked' : p.status);
    return [
      top(projectHash(project, archived), project, known(`${project}/${feature.name}`, feature.title), errorIcon(feature.error)),
      h('code', { class: 'path' }, feature.name),
      !archived && actions(project, feature, command),
      feature.error && h('p', { class: 'form-error' }, feature.error),
      feature.description?.trim() && foldedDescription(project, archived, feature),
      feature.phases.length ? '' : h('p', { class: 'empty' }, 'No phases yet.'),
      (archived ? ['done'] : STATUSES).map(status => {
        const phases = feature.phases.filter(p => groupOf(p) === status);
        return phases.length > 0 && h('section', { class: `group ${status}` },
          h('h2', {}, LABELS[status], ' ', h('span', { class: 'count' }, phases.length)),
          phases.map(p => h('a', { class: 'card', href: phaseHash(project, feature.name, archived, p.file) },
            h('strong', {}, known(`${project}/${feature.name}/${p.file}`, p.name), errorIcon(p.error)),
            h('span', { class: 'status' }, LABELS[status]),
            p.description.trim() && markdown(p.description.trim().split('\n').slice(0, 3).join('\n')))));
      }),
    ];
  },

  phase: (route, data) => {
    const { project, archived, phase: file } = route;
    const { feature } = data;
    const phase = feature.phases.find(p => p.file === file);
    const back = featureHash(project, feature.name, archived);
    if (!phase) return [top(back, feature.title, 'Phase not found'), h('p', { class: 'empty' }, `${file} is gone.`)];
    const status = archived ? 'done' : phase.error ? 'blocked' : phase.status;
    return [
      top(back, feature.title, known(`${project}/${feature.name}/${file}`, phase.name), errorIcon(phase.error)),
      h('div', { class: `meta ${status}` },
        h('span', { class: 'status' }, LABELS[status]),
        h('code', {}, phase.file),
        phase.updated_at > 0 && h('small', {}, `Updated ${new Date(phase.updated_at).toLocaleString()}`)),
      phase.error && h('p', { class: 'form-error' }, phase.error),
      phase.description.trim() ? markdown(phase.description) : h('p', { class: 'muted' }, 'No description.'),
    ];
  },
};

function foldedDescription(project, archived, feature) {
  const key = `${archived ? 'archived' : 'open'}:${project}/${feature.name}`;
  return foldable(markdown(feature.description, 'feature-description'), descriptionShown.get(key) ?? false, e => descriptionShown.set(key, e));
}

function errorIcon(error) {
  return error && h('span', { class: 'error-icon', role: 'img', title: error, 'aria-label': `Error: ${error}` }, '!');
}

// The open feature's actions: Terminal full width, then one row of the rest. A blocked Merge shows why below the row.
function actions(project, feature, command) {
  const hash = featureHash(project, feature.name);
  const blocker = mergeBlocker(feature);
  return h('div', { class: 'actions' },
    command && h('a', { class: 'button primary', id: 'terminal', href: `${hash}/terminal` }, 'Terminal'),
    h('div', { class: 'buttons' },
      h('a', { class: 'button', id: 'edit', href: `${hash}/edit` }, 'Edit'),
      blocker ? h('button', { type: 'button', id: 'merge', disabled: true, 'aria-describedby': 'merge-blocker' }, 'Merge')
        : h('a', { class: 'button', id: 'merge', href: `${hash}/merge` }, 'Merge'),
      h('a', { class: 'button', id: 'remove', href: `${hash}/remove` }, 'Remove')),
    blocker && h('small', { id: 'merge-blocker' }, blocker));
}

// Shows the form's skeleton, loads the feature once, then calls fill(feature) to build the form; a load error shows instead.
let formSeq = 0;
async function formScreen({ project, feature }, title, fill) {
  const seq = ++formSeq;
  const hash = location.hash;
  // Left, or entered again meanwhile.
  const stale = () => seq !== formSeq || location.hash !== hash;
  const back = featureHash(project, feature);
  main.replaceChildren(top(back, titles.get(`${project}/${feature}`) ?? feature, title), skeleton('line', 2), skeleton('block'));
  main.setAttribute('aria-busy', 'true');
  scrollTo(0, 0);
  let found;
  try {
    found = await api.getFeature(project, feature);
  } catch (err) {
    if (stale()) return;
    // The hash's key stays, so change events do not reload it: leaving and coming back tries again.
    render([top(back, feature, title), h('p', { class: 'empty' }, `Could not load: ${message(err)}`)]);
    return;
  }
  if (stale()) return;
  render([top(back, found.title, title), ...fill(found)]);
}

// Merge or Remove: a confirmation that ends the open feature, then goes to done(project, feature).
function endForm(route, { verb, question, blocker: blockerOf = () => null, call, partial, done, where }) {
  return formScreen(route, verb, feature => {
    const { project } = route;
    const blocker = blockerOf(feature);
    const error = h('p', { class: 'form-error', role: 'alert', hidden: true });
    const submit = h('button', { type: 'submit', class: 'primary danger' }, verb);
    const next = done(project, feature.name);

    async function end(e) {
      e.preventDefault();
      error.hidden = true;
      submit.disabled = true;
      try {
        await call(project, feature.name);
        // Replaced, so Back does not return to the form of a feature that is gone.
        if (form.isConnected) location.replace(next);
      } catch (err) {
        let text = message(err);
        // Only the cleanup failed: the feature is no longer open.
        if (text.startsWith(partial)) {
          if (form.isConnected) location.replace(next);
          return showError(text);
        }
        // The reply was lost, not the command refused.
        if (!api.isConnected()) text += `. The ${verb.toLowerCase()} may have finished: check ${where}.`;
        if (!form.isConnected) return showError(text);
        // Git's stderr, for example uncommitted changes or a conflict.
        error.textContent = text;
        error.hidden = false;
      } finally {
        submit.disabled = false;
      }
    }

    const form = h('form', { class: 'form', onsubmit: end },
      h('p', {}, question(feature)),
      h('code', { class: 'path' }, feature.name),
      blocker ? h('p', { class: 'form-error' }, blocker) : error,
      h('div', { class: 'buttons' },
        h('a', { class: 'button', href: featureHash(project, feature.name) }, 'Cancel'),
        !blocker && submit));
    return [form];
  });
}

const FORMS = {
  edit: route => formScreen(route, 'Edit description', feature => {
    const { project } = route;
    const description = h('textarea', { name: 'description', rows: 12, required: true, value: feature.description });
    const error = h('p', { class: 'form-error', role: 'alert', hidden: true });
    const submit = h('button', { type: 'submit', class: 'primary' }, 'Save');
    description.addEventListener('input', () => { error.hidden = true; });

    async function save(e) {
      e.preventDefault();
      if (!description.value.trim()) {
        error.textContent = 'A feature needs a description.';
        error.hidden = false;
        return;
      }
      submit.disabled = true;
      try {
        // The form is not rebuilt on changes: do not overwrite what the desktop or an agent wrote meanwhile.
        const fresh = await api.getFeature(project, feature.name);
        if (fresh.description !== feature.description) {
          throw 'The description changed on the desktop meanwhile. Copy your text, then leave and edit again.';
        }
        await api.setFeatureDescription(project, feature.name, description.value);
        // Replaced, so Back does not return to the form.
        if (form.isConnected) location.replace(featureHash(project, feature.name));
      } catch (err) {
        if (!form.isConnected) return showError(message(err));
        error.textContent = message(err);
        error.hidden = false;
      } finally {
        submit.disabled = false;
      }
    }

    const form = h('form', { class: 'form', onsubmit: save },
      h('label', {}, h('span', {}, 'Description and plan'), description),
      error,
      submit);
    return [form];
  }),

  merge: route => endForm(route, {
    verb: 'Merge',
    question: f => `Squash merge ${f.title} into main as one commit and remove its worktree and branch?`,
    blocker: mergeBlocker,
    call: api.mergeFeature,
    partial: 'merged, but',
    // The merged feature is in the archive.
    done: (project, feature) => featureHash(project, feature, true),
    where: 'the archive',
  }),

  remove: route => endForm(route, {
    verb: 'Remove',
    question: f => `Delete the worktree and the branch ${f.name} of ${f.title}? Uncommitted changes and commits not merged into main are lost.`,
    call: api.removeFeature,
    partial: 'removed, but',
    done: project => projectHash(project),
    where: 'the backlog',
  }),
};

function renderNew({ project }) {
  const name = h('input', { name: 'name', required: true, maxLength: 100, autocomplete: 'off', spellcheck: true });
  const slug = h('code', { class: 'path' });
  const description = h('textarea', { name: 'description', rows: 8, required: true });
  const error = h('p', { class: 'form-error', role: 'alert', hidden: true });
  const submit = h('button', { type: 'submit', class: 'primary' }, 'Create');
  const update = () => {
    slug.textContent = slugify(name.value) || '<name>';
    error.hidden = true;
  };
  name.addEventListener('input', update);
  update();

  async function create(e) {
    e.preventDefault();
    const folder = slugify(name.value);
    if (!folder) {
      error.textContent = 'The name needs a Latin letter or digit.';
      error.hidden = false;
      return;
    }
    submit.disabled = true;
    try {
      await api.createFeature(project, folder, name.value.replace(/\s+/g, ' ').trim(), description.value);
      if (form.isConnected) go(featureHash(project, folder));
    } catch (err) {
      // Git's stderr goes here, for example a missing user.name.
      error.textContent = message(err);
      error.hidden = false;
    } finally {
      submit.disabled = false;
    }
  }

  const form = h('form', { class: 'form', onsubmit: create },
    h('label', {}, h('span', {}, 'Name'), name, slug),
    h('label', {}, h('span', {}, 'Description and plan'), description),
    error,
    submit);
  main.replaceChildren(top(projectHash(project), project, 'New feature'), form);
  scrollTo(0, 0);
}

// --- Install and pairing ---

let pairError = null;
// Stops the camera; replaced while a scan runs.
let stopScan = () => {};

function renderSetup() {
  hideSplash();
  shownKey = 'none';
  closeTerminal();
  const ticket = pairTicket(location.hash);
  if (!standalone && !inBrowser && !paired) return renderInstall();
  const url = h('input', { name: 'url', placeholder: 'https://…#pair=…', autocomplete: 'off', spellcheck: false, value: ticket ? location.href : '' });
  const name = h('input', { name: 'name', maxLength: 50, autocomplete: 'off', value: defaultName(navigator.userAgent) });
  const error = h('p', { class: 'form-error', role: 'alert', hidden: !pairError }, pairError ?? '');
  const submit = h('button', { type: 'submit', class: 'primary' }, 'Pair');
  const video = h('video', { class: 'scan', playsInline: true, muted: true, hidden: true });
  const scan = h('button', { type: 'button', onclick: startScan }, 'Scan QR');
  pairError = null;

  async function pair(e) {
    e?.preventDefault();
    stopScan();
    const ticket = pairTicket(url.value);
    if (!ticket) {
      error.textContent = 'Paste the URL from Slipway\'s Phone dialog, with #pair= in it.';
      error.hidden = false;
      return;
    }
    error.hidden = true;
    submit.disabled = true;
    try {
      await api.pair(ticket, name.value.trim());
      paired = true;
      outdated = false;
      showBanner(null);
      history.replaceState(null, '', location.pathname + location.search);
      load();
    } catch (err) {
      error.textContent = message(err);
      error.hidden = false;
      // A failed new pairing leaves the stored one: reconnect to it.
      connect();
    } finally {
      submit.disabled = false;
    }
  }

  async function startScan() {
    stopScan();
    error.hidden = true;
    let stream;
    try {
      stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'environment' }, audio: false });
    } catch (err) {
      error.textContent = `No camera: ${message(err)}. Paste the URL instead.`;
      error.hidden = false;
      return;
    }
    let frame;
    stopScan = () => {
      cancelAnimationFrame(frame);
      stream.getTracks().forEach(t => t.stop());
      video.hidden = true;
      scan.hidden = false;
      stopScan = () => {};
    };
    video.srcObject = stream;
    video.hidden = false;
    scan.hidden = true;
    await video.play().catch(() => {});
    const canvas = document.createElement('canvas');
    const ctx = canvas.getContext('2d', { willReadFrequently: true });
    const tick = () => {
      if (!video.isConnected) return stopScan();
      if (video.videoWidth) {
        // Scaled down: jsQR on full camera frames is too slow on phones.
        const scale = Math.min(1, 640 / video.videoWidth);
        canvas.width = video.videoWidth * scale;
        canvas.height = video.videoHeight * scale;
        ctx.drawImage(video, 0, 0, canvas.width, canvas.height);
        const code = jsQR(ctx.getImageData(0, 0, canvas.width, canvas.height).data, canvas.width, canvas.height, { inversionAttempts: 'dontInvert' });
        if (code && pairTicket(code.data)) {
          url.value = code.data;
          return pair();
        }
      }
      frame = requestAnimationFrame(tick);
    };
    tick();
  }

  main.replaceChildren(
    top(paired ? '#/' : null, 'Projects', 'Pair with Slipway'),
    h('p', {}, 'On the desktop, open Slipway\'s Phone dialog and scan its QR code, or paste its URL.'),
    h('form', { class: 'form', onsubmit: pair },
      scan, video,
      h('label', {}, h('span', {}, 'Pairing URL'), url),
      h('label', {}, h('span', {}, 'Phone name'), name),
      error,
      submit));
  // A pairing URL opened in the installed app pairs right away.
  if (standalone && ticket) pair();
}

function renderInstall() {
  main.replaceChildren(
    h('div', { class: 'install' },
      h('img', { src: 'icons/icon-192.png', alt: '', width: 96, height: 96 }),
      h('h1', {}, 'Install Slipway'),
      installPrompt
        ? h('button', { type: 'button', class: 'primary', onclick: install }, 'Install')
        : h('p', {}, ios ? 'Tap Share, then Add to Home Screen. Then open Slipway from the Home Screen and scan the QR code again.'
          : 'Install this app from the browser menu, then open it and scan the QR code again.'),
      h('a', { href: '', class: 'link', onclick: e => { e.preventDefault(); inBrowser = true; load(); } }, 'Use in this browser')));
}

async function install() {
  const prompt = installPrompt;
  installPrompt = null;
  prompt.prompt();
  await prompt.userChoice;
  load();
}

addEventListener('beforeinstallprompt', e => {
  e.preventDefault();
  installPrompt = e;
  if (!paired && !inBrowser) load();
});

// --- Terminal ---

// The open terminal: {key, xterm, fit, handle, opening, ended, input}.
let term = null;
const encoder = new TextEncoder();
const KEYS = [['Esc', '\x1b'], ['Tab', '\t'], ['⇧Tab', '\x1b[Z'], ['^C', '\x03'], ['←', 'D'], ['↑', 'A'], ['↓', 'B'], ['→', 'C']];

function renderTerminal({ project, feature }) {
  const key = `${project}/${feature}`;
  if (term?.key !== key) {
    closeTerminal();
    shownKey = 'none';
    const xterm = new Terminal({ cursorBlink: true, fontFamily: "ui-monospace, 'SF Mono', Menlo, monospace", fontSize: 13 });
    const fit = new FitAddon.FitAddon();
    xterm.loadAddon(fit);
    const t = term = { key, project, feature, xterm, fit, handle: null, opening: false, ended: false, input: Promise.resolve() };
    // Chained, so keystrokes reach the PTY in order.
    const send = bytes => { if (t.handle) { const handle = t.handle; t.input = t.input.then(() => handle.write(bytes)).catch(() => {}); } };
    xterm.onData(data => send(encoder.encode(data)));
    // Non-UTF-8 input such as legacy mouse reports: one byte per character.
    xterm.onBinary(data => send(Uint8Array.from(data, c => c.charCodeAt(0) & 0xff)));
    xterm.onResize(({ cols, rows }) => t.handle?.resize(cols, rows).catch(() => {}));
    const el = h('div', { class: 'xterm-box' });
    // xterm's own touch handlers scroll in JS without momentum and do nothing while mouse tracking is on.
    // The alternate buffer (less, vim) has no scrollback: a swipe there goes to xterm as a wheel, which it sends to the program.
    let touchY;
    el.addEventListener('touchstart', e => { e.stopPropagation(); touchY = e.touches[0].clientY; }, { capture: true, passive: true });
    el.addEventListener('touchmove', e => {
      e.stopPropagation();
      const { clientX, clientY } = e.touches[0];
      if (xterm.buffer.active.type === 'alternate') xterm.element.dispatchEvent(new WheelEvent('wheel', { deltaY: touchY - clientY, clientX, clientY, bubbles: true, cancelable: true }));
      touchY = clientY;
    }, { capture: true, passive: true });
    // The key buttons keep the focus in the terminal, so the on-screen keyboard stays open.
    const keys = h('div', { class: 'keys' }, KEYS.map(([label, seq]) => h('button', { type: 'button',
      onpointerdown: e => e.preventDefault(),
      onclick: () => {
        // Arrows follow the program's cursor key mode.
        const bytes = seq.length === 1 && seq >= 'A' ? `${xterm.modes.applicationCursorKeysMode ? '\x1bO' : '\x1b['}${seq}` : seq;
        send(encoder.encode(bytes));
        xterm.focus();
      } }, label)));
    t.note = h('small', { class: 'muted' });
    main.replaceChildren(h('div', { class: 'terminal-screen' },
      top(featureHash(project, feature), titles.get(key) ?? feature, titles.get(key) ?? feature, t.note), el, keys));
    xterm.open(el);
    new ResizeObserver(() => { if (el.offsetWidth) fit.fit(); }).observe(el);
    fit.fit();
    xterm.focus();
  }
  if (!term.handle && !term.opening && !term.ended && api.isConnected()) attach(term);
  term.note.textContent = term.ended ? 'Ended' : api.isConnected() ? '' : 'Offline';
}

async function attach(t) {
  t.opening = true;
  // The replay redraws everything: a reattach after a lost connection starts from an empty screen.
  t.xterm.reset();
  try {
    const handle = await api.terminalOpen(t.project, t.feature, t.xterm.cols, t.xterm.rows, data => t.xterm.write(data));
    if (term !== t) return handle.close();
    t.handle = handle;
    handle.exited.then(code => {
      if (t.handle !== handle) return;
      t.handle = null;
      // null: detached or disconnected; a reconnect reattaches. The exit note comes in the output.
      if (code !== null) t.ended = true;
      if (term === t) t.note.textContent = t.ended ? 'Ended' : 'Offline';
    });
  } catch (err) {
    // Offline: a reconnect reattaches.
    if (!api.isConnected()) return;
    t.ended = true;
    t.xterm.write(`\r\n[could not start: ${message(err)}]\r\n`);
  } finally {
    t.opening = false;
  }
}

// Detaches; the process keeps running on the desktop.
function closeTerminal() {
  if (!term) return;
  term.handle?.close().catch(() => {});
  term.xterm.dispose();
  term = null;
}

// The on-screen keyboard shrinks the visual viewport, not the layout one: the terminal screen follows it.
function fitViewport() {
  const vv = visualViewport;
  document.documentElement.style.setProperty('--vh', `${vv.height}px`);
  document.documentElement.style.setProperty('--vt', `${vv.offsetTop}px`);
}
visualViewport.addEventListener('resize', fitViewport);
visualViewport.addEventListener('scroll', fitViewport);
fitViewport();

// --- Updates ---

// shortcut: no service worker on localhost, so local edits show without a new version; test it on 127.0.0.1.
if ('serviceWorker' in navigator && location.hostname !== 'localhost') {
  navigator.serviceWorker.register('sw.js').then(reg => {
    const offer = worker => {
      // The first install is not an update.
      if (!navigator.serviceWorker.controller) return;
      $('update').hidden = false;
      $('update').onclick = () => worker.postMessage('skipWaiting');
    };
    if (reg.waiting) offer(reg.waiting);
    reg.addEventListener('updatefound', () => {
      const worker = reg.installing;
      worker.addEventListener('statechange', () => { if (worker.state === 'installed') offer(worker); });
    });
  }).catch(err => console.warn('service worker:', err));
  navigator.serviceWorker.addEventListener('controllerchange', () => location.reload());
}

// --- Wiring ---

addEventListener('hashchange', load);
api.onChange(load);
document.addEventListener('visibilitychange', () => {
  if (document.visibilityState === 'visible') {
    retries = 0;
    connect();
  } else {
    stopScan();
  }
});

paired = await api.isPaired().catch(err => {
  showError(`Could not read the pairing: ${message(err)}`);
  return false;
});
// Backstop: `api.connect()` and `isPaired()` have no timeout, so a stalled relay or IndexedDB must not keep the splash up.
setTimeout(hideSplash, 10000);
if (paired) document.getElementById('splash-status').textContent = 'Connecting to the desktop…';
connect();
load();
