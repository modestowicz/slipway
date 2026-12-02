import * as api from './api.js';
import { STATUSES, LABELS, h, markdown, slugify, featureStatus, statusDot } from '../web/shared.js';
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

async function connect() {
  clearTimeout(retryTimer);
  if (!paired || connecting || outdated || api.isConnected()) return;
  connecting = true;
  try {
    await api.connect();
    retries = 0;
    showBanner(null);
    load();
  } catch (reason) {
    closed(reason);
  } finally {
    connecting = false;
  }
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
  if (/protocol version/.test(reason)) {
    outdated = true;
    return showBanner('Update Slipway on the desktop, or reload the app');
  }
  showBanner('Desktop offline, retrying');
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
let shownKey = '';

async function load() {
  const seq = ++loadSeq;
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
  if (!api.isConnected()) {
    // Another screen's content stays up only for its own hash.
    if (shownKey.split('\n')[0] !== location.hash) {
      main.replaceChildren(h('p', { class: 'empty' }, 'Connecting to the desktop…'));
      shownKey = `${location.hash}\n`;
    }
    return;
  }
  try {
    const data = await fetchData(route);
    if (seq !== loadSeq) return; // a newer load started meanwhile
    const key = `${location.hash}\n${JSON.stringify(data)}`;
    if (key === shownKey) return;
    shownKey = key;
    main.replaceChildren(...SCREENS[route.view](route, data).flat().filter(c => c != null && c !== false && c !== ''));
    scrollTo(0, 0);
  } catch (err) {
    if (seq === loadSeq) showError(`Load failed: ${message(err)}`);
  }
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

const top = (back, backLabel, title, ...extra) => h('header', { class: 'top' },
  back && h('a', { class: 'back', href: back }, `‹ ${backLabel}`),
  h('h1', {}, title), ...extra);

const SCREENS = {
  projects: (_, projects) => [
    h('div', { class: 'brand' }, h('img', { src: '../web/icon.svg', alt: '', width: 28, height: 28 }), 'Slipway'),
    top(null, '', 'Projects'),
    projects.length
      ? h('ul', { class: 'list' }, projects.map(p => h('li', {}, h('a', { href: projectHash(p.name) },
        h('strong', {}, p.name), p.description.trim() && h('small', {}, p.description.trim().split('\n')[0])))))
      : h('p', { class: 'empty' }, 'No projects in the desktop\'s repos folder.'),
  ],

  features: ({ project, archived }, features) => [
    top('#/', 'Projects', project),
    h('nav', { class: 'tabs' },
      h('a', { href: projectHash(project), class: archived ? '' : 'selected' }, 'Backlog'),
      h('a', { href: projectHash(project, true), class: archived ? 'selected' : '' }, 'Archive')),
    !archived && h('a', { class: 'button primary new', href: `${projectHash(project)}/new` }, 'New feature'),
    features.length
      ? h('ul', { class: 'list' }, features.map(f => h('li', {}, h('a', { href: featureHash(project, f.name, archived) },
        !archived && statusDot(featureStatus(f)),
        h('strong', {}, f.title, errorIcon(f.error)),
        h('small', {}, archived ? `${f.phases.length} ${f.phases.length === 1 ? 'phase' : 'phases'}` : f.name)))))
      : h('p', { class: 'empty' }, archived ? 'No merged features yet.' : 'No open features in this project.'),
  ],

  feature: ({ project, archived }, { feature, command }) => {
    // A merged feature is done as a whole; otherwise an invalid phase counts as blocked, as on the desktop.
    const groupOf = p => (archived ? 'done' : p.error ? 'blocked' : p.status);
    return [
      top(projectHash(project, archived), project, feature.title, errorIcon(feature.error)),
      h('code', { class: 'path' }, feature.name),
      command && h('a', { class: 'button primary', id: 'terminal', href: `${featureHash(project, feature.name)}/terminal` }, 'Terminal'),
      feature.error && h('p', { class: 'form-error' }, feature.error),
      feature.description?.trim() && markdown(feature.description),
      feature.phases.length ? '' : h('p', { class: 'empty' }, 'No phases yet.'),
      (archived ? ['done'] : STATUSES).map(status => {
        const phases = feature.phases.filter(p => groupOf(p) === status);
        return phases.length > 0 && h('section', { class: `group ${status}` },
          h('h2', {}, LABELS[status], ' ', h('span', { class: 'count' }, phases.length)),
          phases.map(p => h('a', { class: 'card', href: phaseHash(project, feature.name, archived, p.file) },
            h('strong', {}, p.name, errorIcon(p.error)),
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
      top(back, feature.title, phase.name, errorIcon(phase.error)),
      h('div', { class: `meta ${status}` },
        h('span', { class: 'status' }, LABELS[status]),
        h('code', {}, phase.file),
        phase.updated_at > 0 && h('small', {}, `Updated ${new Date(phase.updated_at).toLocaleString()}`)),
      phase.error && h('p', { class: 'form-error' }, phase.error),
      phase.description.trim() ? markdown(phase.description) : h('p', { class: 'muted' }, 'No description.'),
    ];
  },
};

function errorIcon(error) {
  return error && h('span', { class: 'error-icon', role: 'img', title: error, 'aria-label': `Error: ${error}` }, '!');
}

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
  shownKey = '';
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
    top(paired ? '#/' : null, 'Cancel', 'Pair with Slipway'),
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
    shownKey = '';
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
      top(featureHash(project, feature), feature, 'Terminal', t.note), el, keys));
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
connect();
load();
