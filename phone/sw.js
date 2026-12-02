// The app shell, served from the cache. The deploy writes its version here, so each deploy gets a new cache.
const VERSION = 'dev';
const CACHE = `slipway-${VERSION}`;
const SHELL = [
  './', 'app.js', 'api.js', 'route.js', 'style.css', 'manifest.webmanifest',
  'icons/icon-180.png', 'icons/icon-192.png', 'icons/icon-512.png',
  'pkg/slipway_phone.js', 'pkg/slipway_phone_bg.wasm',
  '../web/shared.js', '../web/icon.svg', '../web/vendor/xterm/xterm.js', '../web/vendor/xterm/xterm.css',
  '../web/vendor/xterm/addon-fit.js', '../web/vendor/marked/marked.umd.js', '../web/vendor/jsqr/jsQR.js',
];

// `reload` skips the HTTP cache: Pages caches for 10 minutes, so a new worker could otherwise store the old files.
self.addEventListener('install', e => e.waitUntil(caches.open(CACHE).then(c => c.addAll(SHELL.map(u => new Request(u, { cache: 'reload' }))))));

self.addEventListener('activate', e => e.waitUntil(caches.keys().then(keys =>
  Promise.all(keys.filter(k => k.startsWith('slipway-') && k !== CACHE).map(k => caches.delete(k))))));

// `index.html` is cached as `./`: the query of a launch URL is ignored. Other origins (the relay's `/ping`) go to
// the network directly.
self.addEventListener('fetch', e => {
  if (e.request.method !== 'GET' || new URL(e.request.url).origin !== self.location.origin) return;
  e.respondWith(caches.open(CACHE).then(c => c.match(e.request, { ignoreSearch: true })).then(r => r ?? fetch(e.request)));
});

// The page's "Update available, reload": the waiting worker takes over, and the page reloads on controllerchange.
self.addEventListener('message', e => { if (e.data === 'skipWaiting') self.skipWaiting(); });
