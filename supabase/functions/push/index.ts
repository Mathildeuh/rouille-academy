// Rouille Academy : notifications push (Supabase Edge Function « push »).
//
// - key : la clé publique VAPID, pour que le navigateur s'abonne.
// - subscribe / unsubscribe : un joueur connecté enregistre (ou retire) l'abonnement de ce navigateur,
//   avec l'heure choisie, son fuseau et sa langue.
// - tick : appelé chaque heure par la base (pg_cron, voir docs/COMPTES.md). Il prévient les abonnés dont c'est
//   l'heure, s'ils n'ont pas encore joué au Bug du jour. Un abonné reçoit au plus un rappel par jour (last_sent),
//   donc appeler tick plusieurs fois n'envoie rien de plus : la fonction peut rester publique.
//
// Secrets (supabase secrets set) : VAPID_PUBLIC_KEY, VAPID_PRIVATE_KEY, et SITE_URL si le site a déménagé.

import { createClient } from 'npm:@supabase/supabase-js@2';
import webpush from 'npm:web-push@3.6.7';

// @ts-ignore Deno n'existe pas pendant les tests (site/test/push.js)
const env = (k: string): string | undefined => (typeof Deno !== 'undefined' ? Deno.env.get(k) : undefined);
const SITE = (env('SITE_URL') || 'https://mathildeuh.github.io/rouille-academy/').replace(/\/?$/, '/');
const ORIGINS = (env('ALLOWED_ORIGINS') || new URL(SITE).origin).split(',').map((s) => s.trim()).filter(Boolean);
const BUG_EPOCH = Date.UTC(2026, 11, 1);
const MAX_SUBS = 5; // navigateurs abonnés par compte

/** Seuls les services de push des navigateurs : la fonction n'appelle jamais une adresse quelconque. */
export const PUSH_HOSTS = /^https:\/\/(fcm\.googleapis\.com|updates\.push\.services\.mozilla\.com|[a-z0-9-]+\.notify\.windows\.com|web\.push\.apple\.com)\/[^\s]{1,900}$/;

/** Le jour (AAAA-MM-JJ) et l'heure locale d'un fuseau à un instant donné ; null si le fuseau est inconnu. */
export function localNow(tz: string, at: number): { day: string; hour: number } | null {
  try {
    const p = Object.fromEntries(new Intl.DateTimeFormat('en-CA', { timeZone: tz, year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', hourCycle: 'h23' })
      .formatToParts(new Date(at)).map((x) => [x.type, x.value]));
    return { day: p.year + '-' + p.month + '-' + p.day, hour: Number(p.hour) % 24 };
  } catch (_) {
    return null;
  }
}

export function bugNumber(day: string): number {
  const [y, m, d] = day.split('-').map(Number);
  return Math.max(1, Math.floor((Date.UTC(y, m - 1, d) - BUG_EPOCH) / 864e5) + 1);
}

/** Le texte du rappel, dans la langue du joueur. */
export function message(lang: string, day: string): { title: string; body: string; url: string } {
  const n = bugNumber(day);
  return lang === 'en'
    ? { title: 'Daily bug #' + n, body: 'Today\'s broken code is waiting. Five minutes to fix it, and your streak stays alive.', url: SITE + '#/bug' }
    : { title: 'Bug du jour n°' + n, body: 'Le code cassé du jour t\'attend. Cinq minutes pour le réparer, et ta série continue.', url: SITE + '#/bug' };
}

/** La notification envoyée à l'activation, pour vérifier que tout marche. */
export function testMessage(lang: string, hour: number): { title: string; body: string; url: string } {
  const h = String(hour).padStart(2, '0') + ':00';
  return lang === 'en'
    ? { title: 'Notifications are on', body: 'You will get the daily bug around ' + h + ', unless you have already played.', url: SITE + '#/bug' }
    : { title: 'Notifications activées', body: 'Tu recevras le Bug du jour vers ' + h + ', sauf si tu as déjà joué.', url: SITE + '#/bug' };
}

/** Un abonnement envoyé par le navigateur, vérifié champ par champ ; null s'il est invalide. */
export function cleanSub(b: Record<string, unknown>): { endpoint: string; p256dh: string; auth: string; hour: number; tz: string; lang: string } | null {
  const s = (b.sub || {}) as { endpoint?: unknown; keys?: { p256dh?: unknown; auth?: unknown } };
  const keys = s.keys || {};
  const hour = Number(b.hour);
  const tz = String(b.tz || '');
  const ok = typeof s.endpoint === 'string' && PUSH_HOSTS.test(s.endpoint) &&
    typeof keys.p256dh === 'string' && /^[A-Za-z0-9_-]{40,200}={0,2}$/.test(keys.p256dh) &&
    typeof keys.auth === 'string' && /^[A-Za-z0-9_-]{10,100}={0,2}$/.test(keys.auth) &&
    Number.isInteger(hour) && hour >= 0 && hour <= 23 && tz.length <= 64 && localNow(tz, Date.now()) !== null;
  if (!ok) return null;
  return { endpoint: s.endpoint as string, p256dh: keys.p256dh as string, auth: keys.auth as string, hour, tz, lang: b.lang === 'en' ? 'en' : 'fr' };
}

function cors(origin: string | null): Record<string, string> {
  const h: Record<string, string> = {
    'Access-Control-Allow-Headers': 'authorization, x-client-info, apikey, content-type',
    'Access-Control-Allow-Methods': 'POST, OPTIONS',
    'Vary': 'Origin',
  };
  if (origin && ORIGINS.includes(origin)) h['Access-Control-Allow-Origin'] = origin;
  return h;
}

async function handle(req: Request): Promise<Response> {
  const origin = req.headers.get('Origin');
  const json = (status: number, body: unknown) =>
    new Response(JSON.stringify(body), { status, headers: { ...cors(origin), 'Content-Type': 'application/json' } });
  if (req.method === 'OPTIONS') return new Response(null, { status: 204, headers: cors(origin) });
  if (req.method !== 'POST') return json(405, { error: 'POST' });
  let body: Record<string, unknown>;
  try { body = await req.json(); } catch (_) { return json(400, { error: 'json' }); }

  const pub = env('VAPID_PUBLIC_KEY');
  const priv = env('VAPID_PRIVATE_KEY');
  if (!pub || !priv) return json(503, { error: 'push non configuré' });
  if (body.action === 'key') return json(200, { key: pub });

  const url = env('SUPABASE_URL')!;
  const db = createClient(url, env('SUPABASE_SERVICE_ROLE_KEY')!, { auth: { persistSession: false } });

  if (body.action === 'tick') {
    webpush.setVapidDetails(SITE, pub, priv);
    const now = Date.now();
    const { data: subs } = await db.from('push_subs').select('endpoint, user_id, p256dh, auth, hour, tz, lang, last_sent').limit(5000);
    let sent = 0, skipped = 0, gone = 0;
    for (const s of subs || []) {
      const here = localNow(s.tz, now);
      if (!here || here.hour !== s.hour || s.last_sent === here.day) continue;
      // marqué avant l'envoi : un second tick simultané ne renvoie pas
      const { data: mine } = await db.from('push_subs').update({ last_sent: here.day }).eq('endpoint', s.endpoint)
        .or('last_sent.is.null,last_sent.neq.' + here.day).select('endpoint');
      if (!mine || !mine.length) continue;
      const { data: played } = await db.from('bug_runs').select('day').eq('user_id', s.user_id).eq('day', here.day).maybeSingle();
      if (played) { skipped++; continue; }
      try {
        await webpush.sendNotification({ endpoint: s.endpoint, keys: { p256dh: s.p256dh, auth: s.auth } }, JSON.stringify(message(s.lang, here.day)), { TTL: 3600 * 6, urgency: 'normal' });
        sent++;
      } catch (e) {
        const code = (e as { statusCode?: number }).statusCode;
        if (code === 404 || code === 410) { await db.from('push_subs').delete().eq('endpoint', s.endpoint); gone++; }
        else console.log(JSON.stringify({ push: 'erreur', code }));
      }
    }
    console.log(JSON.stringify({ push: 'tick', sent, skipped, gone }));
    return json(200, { ok: true, sent, skipped, gone });
  }

  // abonnement : seulement pour un joueur connecté
  const asUser = createClient(url, env('SUPABASE_ANON_KEY')!, { global: { headers: { Authorization: req.headers.get('Authorization') || '' } } });
  const { data: who } = await asUser.auth.getUser();
  const user = who && who.user;
  if (!user) return json(401, { error: 'non connecté' });

  if (body.action === 'unsubscribe') {
    const endpoint = String(body.endpoint || '');
    await db.from('push_subs').delete().eq('user_id', user.id).eq('endpoint', endpoint);
    return json(200, { ok: true });
  }
  if (body.action === 'subscribe') {
    const sub = cleanSub(body);
    if (!sub) return json(400, { error: 'abonnement' });
    const { count } = await db.from('push_subs').select('endpoint', { count: 'exact', head: true }).eq('user_id', user.id).neq('endpoint', sub.endpoint);
    if ((count || 0) >= MAX_SUBS) return json(400, { error: 'trop' });
    const { error } = await db.from('push_subs').upsert({ ...sub, user_id: user.id });
    if (error) return json(500, { error: 'base' });
    // une notification tout de suite, sur ce navigateur seulement : le joueur voit que ça marche
    let test = false;
    try {
      webpush.setVapidDetails(SITE, pub, priv);
      await webpush.sendNotification({ endpoint: sub.endpoint, keys: { p256dh: sub.p256dh, auth: sub.auth } }, JSON.stringify(testMessage(sub.lang, sub.hour)), { TTL: 600, urgency: 'normal' });
      test = true;
    } catch (e) {
      console.log(JSON.stringify({ push: 'test', code: (e as { statusCode?: number }).statusCode }));
    }
    return json(200, { ok: true, test });
  }
  return json(400, { error: 'action' });
}

// @ts-ignore Deno n'existe pas pendant les tests
if (typeof Deno !== 'undefined') Deno.serve((req: Request) => handle(req).catch((e) => new Response(JSON.stringify({ error: String(e) }), { status: 500 })));
