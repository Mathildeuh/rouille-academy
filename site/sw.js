// Rouille Academy : service worker des notifications. Il ne met rien en cache ; il affiche le rappel du
// Bug du jour envoyé par la fonction Supabase « push » et ouvre le site au clic.
self.addEventListener('push', (event) => {
  let data = {};
  try { data = event.data ? event.data.json() : {}; } catch (_) { data = {}; }
  const title = typeof data.title === 'string' ? data.title : 'Rouille Academy';
  const url = typeof data.url === 'string' && data.url.startsWith(self.registration.scope) ? data.url : self.registration.scope + '#/bug';
  event.waitUntil(self.registration.showNotification(title, {
    body: typeof data.body === 'string' ? data.body : '',
    icon: 'icon.svg',
    badge: 'icon.svg',
    // le rappel du Bug du jour remplace le précédent ; une alerte d'admin ne l'efface pas
    tag: url.includes('#/admin') ? 'rouille-admin' : 'rouille-bug',
    data: { url },
  }));
});

self.addEventListener('notificationclick', (event) => {
  event.notification.close();
  const url = (event.notification.data && event.notification.data.url) || self.registration.scope;
  event.waitUntil((async () => {
    const tabs = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
    const open = tabs.find((c) => c.url.startsWith(self.registration.scope));
    if (open) {
      await open.focus();
      return open.navigate(url);
    }
    return self.clients.openWindow(url);
  })());
});
