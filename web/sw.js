/* FilePop service worker. Once the app has loaded, it opens without a connection.
   It caches only the app itself (code, icons) and the PDF character maps. It never
   reads, uploads or caches the files you open. */
const APP_CACHE = 'filepop-app-3.1.0';
const MAP_CACHE = 'filepop-maps-1';
const MAP_PREFIX = 'https://cdn.jsdelivr.net/npm/pdfjs-dist@4.10.38/cmaps/';
const SHELL = [
  './',
  './index.html',
  './manifest.webmanifest',
  './icons/icon-192.png',
  './icons/icon-512.png',
  './icons/icon-maskable-512.png',
  './icons/apple-touch-icon.png'
];

self.addEventListener('install', event => {
  event.waitUntil(
    caches.open(APP_CACHE)
      .then(cache => cache.addAll(SHELL))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', event => {
  event.waitUntil(
    caches.keys()
      .then(keys => Promise.all(
        keys.filter(k => k !== APP_CACHE && k !== MAP_CACHE).map(k => caches.delete(k))
      ))
      .then(() => self.clients.claim())
  );
});

self.addEventListener('fetch', event => {
  const req = event.request;
  if (req.method !== 'GET') return;

  if (req.url.startsWith(MAP_PREFIX)) {
    event.respondWith(cacheFirst(MAP_CACHE, req));
    return;
  }
  if (new URL(req.url).origin !== self.location.origin) return;

  // The app shell: answer from cache at once, then refresh the cache in the background.
  // The browser revalidates with the server, so an unchanged file costs almost no data.
  const target = req.mode === 'navigate' ? new Request('./index.html', { cache: 'no-cache' }) : req;
  event.respondWith(staleWhileRevalidate(APP_CACHE, target, event));
});

async function staleWhileRevalidate(name, req, event) {
  const cache = await caches.open(name);
  const cached = await cache.match(req);
  const network = fetch(req, { cache: 'no-cache' }).then(res => {
    if (res && res.ok) cache.put(req, res.clone()).catch(() => {});
    return res;
  });
  event.waitUntil(network.catch(() => {}));
  if (cached) return cached;
  try {
    return await network;
  } catch (err) {
    return Response.error();
  }
}

async function cacheFirst(name, req) {
  const cache = await caches.open(name);
  const hit = await cache.match(req);
  if (hit) return hit;
  try {
    const res = await fetch(req);
    if (res && res.ok) cache.put(req, res.clone()).catch(() => {});
    return res;
  } catch (err) {
    return Response.error();
  }
}
