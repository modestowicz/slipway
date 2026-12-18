// The only module that talks to the WASM session (`pkg/`, `npm run build:phone`) and stores the pairing.
// Same function names as web/api.js where they exist. Commands reject with an error string.

import init, * as wasm from './pkg/slipway_phone.js';

const ready = init();
let session = null;
const changeListeners = [];

// IndexedDB `slipway`, store `kv`: `pairing` is {key: Uint8Array(32), address, name}.
const db = new Promise((resolve, reject) => {
  const req = indexedDB.open('slipway', 1);
  req.onupgradeneeded = () => req.result.createObjectStore('kv');
  req.onsuccess = () => resolve(req.result);
  req.onerror = () => reject(req.error);
});
async function kv(mode, op) {
  const tx = (await db).transaction('kv', mode);
  const req = op(tx.objectStore('kv'));
  return new Promise((resolve, reject) => {
    tx.oncomplete = () => resolve(req.result);
    tx.onerror = tx.onabort = () => reject(tx.error);
  });
}
const getPairing = () => kv('readonly', s => s.get('pairing'));
const putPairing = pairing => kv('readwrite', s => s.put(pairing, 'pairing'));

// True once a desktop address is stored.
export const isPaired = async () => !!(await getPairing())?.address;

// The key stays after an unpair, so pairing again keeps the phone's identity.
export async function unpair() {
  const pairing = await getPairing();
  if (pairing) await putPairing({ key: pairing.key, name: pairing.name });
}

// Pairs with a ticket from a `#pair=` URL and stores the desktop's address; the session stays connected.
export async function pair(ticket, name) {
  await ready;
  const pairing = await getPairing();
  const key = pairing?.key ?? new Uint8Array(wasm.generateKey());
  // Stored before connecting, so a retry after a lost reply uses the key the desktop may have paired.
  // The old address stays until the new pairing succeeds.
  await putPairing({ ...pairing, key, name });
  const seq = ++connectSeq;
  const s = await wasm.connect(key, ticket, name);
  if (seq !== connectSeq) return s.close(), Promise.reject('closed');
  await putPairing({ key, name, address: s.address });
  start(s);
}

// Connects to the stored desktop address. Rejects with the reason, as `onClose` gets it, or `desktop not reachable`
// after 15 s.
export async function connect() {
  await ready;
  const { key, address } = await getPairing();
  const seq = ++connectSeq;
  const s = await wasm.connect(key, address);
  // A pairing started meanwhile: its session wins.
  if (seq !== connectSeq) return s.close(), Promise.reject('closed');
  start(s);
}

let closeListener = () => {};
// Calls back with the reason once the connection ends: `unpaired`, a refused hello, desktop offline, relay lost.
export const onClose = callback => { closeListener = callback; };

// Counts connects and pairs, so only the latest one becomes the session.
let connectSeq = 0;

function start(s) {
  const old = session;
  session = s;
  old?.close();
  // Only the current session's end is reported: pairing again closes the one it replaces.
  s.onClose(reason => {
    if (session !== s) return;
    session = null;
    closeListener(reason);
  });
  s.onEvent(({ event }) => { if (event === 'change') changeListeners.forEach(c => c()); }).catch(() => {});
}

export const isConnected = () => !!session;

function call(cmd, args) {
  return session ? session.call(cmd, args) : Promise.reject('Desktop offline');
}

export const listProjects = () => call('list_projects');
export const listFeatures = project => call('list_features', { project });
export const createFeature = (project, name, title, description) => call('create_feature', { project, name, title, description });
export const getFeature = (project, feature) => call('get_feature', { project, feature });
export const getArchive = project => call('get_archive', { project });
export const setFeatureDescription = (project, feature, description) => call('set_feature_description', { project, feature, description });
export const mergeFeature = (project, feature) => call('merge_feature', { project, feature });
export const removeFeature = (project, feature) => call('remove_feature', { project, feature });

// Starts the feature's process unless it runs, then streams its output to onData as Uint8Array chunks.
// Resolves to a terminal with write(bytes), resize(cols, rows), close() (detaches; the process keeps running)
// and `exited`: resolves with the exit code, or null when detached or the connection ended.
export function terminalOpen(project, feature, cols, rows, onData) {
  return session ? session.terminal(project, feature, cols, rows, onData) : Promise.reject('Desktop offline');
}

// Calls back after a change on disk.
export const onChange = callback => changeListeners.push(callback);
