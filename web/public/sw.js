// Keeps the whole app on this computer so it opens without internet.
// The build fills in the version and the file list.
const CACHE = 'organizer-dev', FILES = []
self.addEventListener('install', e => { self.skipWaiting(); e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES))) })
self.addEventListener('activate', e => e.waitUntil(caches.keys()
  .then(all => Promise.all(all.filter(k => k.startsWith('organizer-') && k !== CACHE).map(k => caches.delete(k))))
  .then(() => self.clients.claim())))
self.addEventListener('fetch', e => {
  const url = new URL(e.request.url)
  if (e.request.method !== 'GET' || url.origin !== location.origin) return
  const saved = r => caches.match(r, { ignoreVary: true })
  // Built files have unique names, so a saved copy is never out of date.
  e.respondWith(url.pathname.startsWith('/assets/')
    ? saved(e.request).then(r => r ?? fetch(e.request))
    : fetch(e.request).catch(async () => (await saved(e.request)) ?? (e.request.mode === 'navigate' ? await saved('/') : undefined) ?? Response.error()))
})
