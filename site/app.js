// Rouille Academy — site (JS pur, sans dépendance).
// Mode « local » : servi par `cargo rouille site`, progression partagée avec la CLI et VS Code.
// Mode « statique » : hébergé (GitHub Pages), lecture des leçons + quiz/défis via le Playground Rust officiel.
'use strict';

const S = { mode: 'static', lang: 'fr', course: null, ui: {}, errors: {}, lints: [], stats: null, root: '' };
const $ = (sel, el = document) => el.querySelector(sel);
const app = $('#app');
// Les fichiers du cours sont revalidés à chaque chargement : jamais de vieux textes après une mise à jour.
// Version du site : la CI ajoute ?v=<commit> à app.js. En ligne, les fichiers du cours prennent la même
// version dans leur adresse et gardent le cache du navigateur tant qu'elle ne change pas ; sans version
// (serveur local, développement), on revalide à chaque fois.
const VER = (() => { try { return new URL(document.currentScript.src).searchParams.get('v') || ''; } catch (_) { return ''; } })();
const FRESH = VER ? {} : { cache: 'no-cache' };
/** Adresse d'un fichier du site, avec la version quand il y en a une. */
function asset(url) {
  return VER ? url + (url.includes('?') ? '&' : '?') + 'v=' + encodeURIComponent(VER) : url;
}
const REPO = 'https://github.com/Mathildeuh/rouille-academy';
const CRAB = '<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 7c-4.4 0-7.5 2.6-7.5 5.6 0 1.2.5 2.3 1.4 3.2L4 18.3l1.2.9 1.9-2.4c1.3.7 3 1.2 4.9 1.2s3.6-.5 4.9-1.2l1.9 2.4 1.2-.9-1.9-2.5c.9-.9 1.4-2 1.4-3.2C19.5 9.6 16.4 7 12 7zm-2.5 4a1 1 0 110 2 1 1 0 010-2zm5 0a1 1 0 110 2 1 1 0 010-2zM3.5 4.5C2 5.6 1.6 7.8 2.7 9.3L4.3 8C3.8 7.4 3.9 6.4 4.5 5.9l1 1.3L6.6 6 4.7 3.6zm17 0L19.3 3.6 17.4 6l1.1 1.2 1-1.3c.6.5.7 1.5.2 2.1l1.6 1.3c1.1-1.5.7-3.7-.8-4.8zM2 13h2.3v1.4H2zm17.7 0H22v1.4h-2.3z"/></svg>';
const PICTO = /[\p{Extended_Pictographic}\u{FE0F}\u{200D}]/gu;

// ------------------------------------------------------------------ utilitaires

/** Texte d'interface. Les pictogrammes (utiles dans le terminal) sont retirés sur le site. */
function t(key, args) {
  const n = args && typeof args.n === 'number' ? args.n : null;
  const one = n !== null && (S.lang === 'fr' ? n < 2 : n === 1) && S.ui[key + '.one'] !== undefined;
  let s = one ? S.ui[key + '.one'] : S.ui[key] !== undefined ? S.ui[key] : key;
  if (args) for (const [k, v] of Object.entries(args)) s = s.split('{' + k + '}').join(String(v));
  return s.replace(PICTO, '').replace(/ {2,}/g, ' ').trim();
}
function esc(s) {
  return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
}
function h(html) {
  const d = document.createElement('div');
  d.innerHTML = html.trim();
  return d.firstElementChild;
}
async function getJSON(url, opts) {
  const r = await fetch(url, Object.assign(opts && opts.method && opts.method !== 'GET' ? {} : FRESH, opts));
  if (!r.ok) {
    let msg = r.status + '';
    try { msg = (await r.json()).error || msg; } catch (_) { /* rien */ }
    throw new Error(msg);
  }
  return r.json();
}
function post(url, body) {
  return getJSON(url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body || {}) });
}
function pad2(n) {
  return String(n).padStart(2, '0');
}
function fmtTime(s) {
  s = Math.max(0, Math.floor(s));
  return Math.floor(s / 60) + ':' + pad2(s % 60);
}
/** Temps à la milliseconde (défis) : 1:04.237. */
function fmtMs(ms) {
  ms = Math.max(0, Math.floor(ms));
  return fmtTime(ms / 1000) + '.' + String(ms % 1000).padStart(3, '0');
}
function toast(html, ms = 4500) {
  const el = h('<div class="toast">' + html + '</div>');
  $('#toasts').appendChild(el);
  setTimeout(() => el.remove(), ms);
}
function confetti() {
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  for (let i = 0; i < 36; i++) {
    const el = h('<div class="confetti ' + 'abc'[i % 3] + '"></div>');
    el.style.left = Math.random() * 100 + '%';
    el.style.animationDuration = 1.4 + Math.random() * 1.6 + 's';
    el.style.animationDelay = Math.random() * 0.4 + 's';
    document.body.appendChild(el);
    setTimeout(() => el.remove(), 3600);
  }
}
const loadingHtml = () => '<div class="loading" role="status" aria-label="' + esc(t('site.loading')) + '">' + CRAB + '</div>';
const local = {
  get(k, d) {
    try { return JSON.parse(localStorage.getItem('rouille.' + k)) ?? d; } catch (_) { return d; }
  },
  set(k, v) {
    localStorage.setItem('rouille.' + k, JSON.stringify(v));
    if (SYNC_KEYS.includes(k) || EXTRA_KEYS.includes(k)) scheduleSync();
  },
};

// ------------------------------------------------------------------ comptes (facultatif, version en ligne)
// Connexion GitHub / Discord via Supabase, activée seulement si site/config.js est rempli (voir docs/COMPTES.md).
// La progression reste d'abord dans le navigateur ; une fois connecté, elle est fusionnée avec celle du compte puis
// synchronisée à chaque changement.

const SYNC_KEYS = ['done', 'quiz', 'defis', 'days'];
// Suivent aussi le compte d'un appareil à l'autre : gels de série, parties du Bug du jour (les 5 essais),
// carnet d'erreurs, révisions de Ferris, golf et boss.
const EXTRA_KEYS = ['freeze', 'bug', 'carnet', 'review', 'golf', 'boss', 'wear'];
const Account = { sb: null, user: null, timer: null, pseudo: '', profiles: true, ranking: null, ready: null };
const PSEUDO = /^[A-Za-z0-9_-]{3,20}$/;

function accountEnabled() {
  const c = window.ROUILLE_CONFIG || {};
  return S.mode === 'static' && !!(c.supabaseUrl && c.supabaseAnonKey);
}

/**
 * supabase-js 2.120.0, copié tel quel depuis le paquet npm officiel (dist/umd) dans site/vendor/ : aucun
 * module tiers chargé à la volée, et le navigateur refuse le fichier si son empreinte (SRI) ne correspond pas.
 * Mise à jour : voir docs/COMPTES.md, « Mettre à jour supabase-js ».
 */
const SUPABASE_JS = { src: 'vendor/supabase-js-2.120.0.js', integrity: 'sha384-52qrr4g2otI6DO3GY9aVkrMvpcIQmZsUFXzMF3SqV/x7cWDxfdXmNBaNj1lio1MV' };
function loadSupabase() {
  if (window.supabase && window.supabase.createClient) return Promise.resolve(window.supabase);
  return new Promise((ok, ko) => {
    const s = document.createElement('script');
    s.src = SUPABASE_JS.src;
    s.integrity = SUPABASE_JS.integrity;
    s.crossOrigin = 'anonymous';
    s.onload = () => (window.supabase && window.supabase.createClient ? ok(window.supabase) : ko(new Error('supabase-js')));
    s.onerror = () => ko(new Error('supabase-js'));
    document.head.appendChild(s);
  });
}

async function accountInit() {
  if (!accountEnabled()) return;
  try {
    const { createClient } = await loadSupabase();
    const c = window.ROUILLE_CONFIG;
    Account.sb = createClient(c.supabaseUrl, c.supabaseAnonKey, { auth: { flowType: 'pkce', detectSessionInUrl: true, persistSession: true } });
    const { data } = await Account.sb.auth.getSession();
    if (/[?&](code|error)=/.test(location.search)) history.replaceState(null, '', location.pathname + location.hash);
    Account.user = data.session ? data.session.user : null;
    // La session gardée dans le navigateur peut viser un compte supprimé entre-temps : on demande au serveur.
    if (Account.user && !(await accountAlive())) return renderHeader();
    Account.sb.auth.onAuthStateChange((_event, session) => {
      const user = session ? session.user : null;
      const changed = (user && user.id) !== (Account.user && Account.user.id);
      Account.user = user;
      if (changed) { Account.pseudo = ''; Account.ranking = null; }
      if (changed && user) syncDown().then(loadProfile);
      if (changed) renderHeader();
    });
    if (Account.user) await syncDown().then(loadProfile);
  } catch (e) {
    console.warn('Comptes indisponibles :', e);
    Account.sb = null;
  }
  renderHeader();
}

function localProgress() {
  return { done: local.get('done', {}), quiz: local.get('quiz', {}), defis: local.get('defis', {}), days: local.get('days', []),
    extra: Object.fromEntries(EXTRA_KEYS.map((k) => [k, local.get(k, {})])) };
}
/** Les données en plus : des objets, de taille raisonnable ; le reste est ignoré. */
function cleanExtra(x) {
  const out = {};
  const o = x && typeof x === 'object' && !Array.isArray(x) ? x : {};
  for (const k of EXTRA_KEYS) {
    const v = o[k];
    if (v && typeof v === 'object' && !Array.isArray(v) && JSON.stringify(v).length <= 30000) out[k] = v;
  }
  return out;
}
/** Fusion des données en plus : rien ne se perd, et une partie finie ne se rejoue pas ailleurs. */
function mergeExtra(a, b) {
  a = cleanExtra(a);
  b = cleanExtra(b);
  const byKey = (x, y, pick) => {
    const out = Object.assign({}, y || {});
    for (const [k, v] of Object.entries(x || {})) out[k] = out[k] === undefined ? v : pick(v, out[k]);
    return out;
  };
  const out = {};
  // Bug du jour : une partie finie l'emporte, sinon celle qui a le plus d'essais
  out.bug = byKey(a.bug, b.bug, (x, y) => (!!x.done !== !!y.done ? (x.done ? x : y) : ((y.tries || []).length > (x.tries || []).length ? y : x)));
  // gels : l'état qui a servi le plus de jours est le plus récent ; à égalité, le stock le plus grand
  const fa = a.freeze || {}, fb = b.freeze || {};
  const ua = Array.isArray(fa.used) ? fa.used.length : 0, ub = Array.isArray(fb.used) ? fb.used.length : 0;
  const f = ua !== ub ? (ua > ub ? fa : fb) : ((Number(fa.n) || 0) >= (Number(fb.n) || 0) ? fa : fb);
  const earned = [fa.earned, fb.earned].filter((d) => typeof d === 'string').sort().pop() || '';
  if (Object.keys(fa).length || Object.keys(fb).length) out.freeze = { ...f, earned };
  out.carnet = byKey(a.carnet, b.carnet, (x, y) => ({ first: [x.first, y.first].filter(Boolean).sort()[0], n: Math.max(Number(x.n) || 0, Number(y.n) || 0) }));
  out.review = byKey(a.review, b.review, (x, y) => ((Number(y.step) || 0) > (Number(x.step) || 0) ? y : x));
  out.golf = byKey(a.golf, b.golf, (x, y) => ((Number(y.chars) || Infinity) < (Number(x.chars) || Infinity) ? y : x));
  out.boss = byKey(a.boss, b.boss, (x, y) => (y && y.won && !(x && x.won) ? y : x));
  // l'accessoire de Ferris : un simple choix, le plus récent l'emporte
  const wa = a.wear || {}, wb = b.wear || {};
  if (wa.id !== undefined || wb.id !== undefined) out.wear = String(wb.at || '') >= String(wa.at || '') ? wb : wa;
  return cleanExtra(out);
}

/**
 * Une progression venue d'ailleurs (fichier importé, compte) : seulement des niveaux qui existent
 * et des valeurs possibles. XP d'un exercice ≤ difficulté × 10, score de quiz ≤ nombre de questions,
 * temps de défi entre 1 s et une semaine, jours au format AAAA-MM-JJ et pas dans le futur.
 */
function cleanProgress(p) {
  const obj = (o) => (o && typeof o === 'object' && !Array.isArray(o) ? o : {});
  p = obj(p);
  const keep = (o, known, ok) => {
    const out = {};
    for (const [k, v] of Object.entries(obj(o))) {
      if (known.has(k) && typeof v === 'number' && Number.isFinite(v) && ok(v, known.get(k))) out[k] = v;
    }
    return out;
  };
  const ex = new Map(allExercises().map((e) => [e.id, e]));
  const ch = new Map(S.course.chapters.map((c) => [c.id, c]));
  const df = new Map((S.course.defis || []).map((d) => [d.id, d]));
  const tomorrow = dayKey(new Date(Date.now() + 864e5));
  const days = Array.isArray(p.days) ? p.days : [];
  return {
    done: keep(p.done, ex, (v, e) => v >= 0 && v <= (e.difficulty || 1) * 10),
    quiz: keep(p.quiz, ch, (v, c) => Number.isInteger(v) && v >= 0 && v <= (c.quiz || []).length),
    defis: keep(p.defis, df, (v) => v >= 1 && v <= 7 * 86400),
    days: [...new Set(days.filter((d) => typeof d === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(d) && d <= tomorrow))].sort().slice(-5000),
  };
}

/** Les clés d'un fichier importé qu'on peut reprendre en plus de la progression, avec leur forme attendue. */
const IMPORT_EXTRA = [
  [/^draft\.[\w./-]{1,200}$/, (v) => typeof v === 'string' && v.length <= 200000],
  [/^(hint|solution)\.[\w-]{1,80}$/, (v) => v === true],
  [/^end_seen$/, (v) => typeof v === 'boolean'],
  [/^missed\.[\w-]{1,80}$/, (v) => v === true],
  // carnet d'erreurs, révisions de Ferris, gels de série, parties du Bug du jour
  [/^(carnet|review|freeze|bug|boss|golf|wear)$/, (v) => !!v && typeof v === 'object' && !Array.isArray(v) && JSON.stringify(v).length <= 50000],
  [/^reminder_at$/, (v) => typeof v === 'string' && /^\d{2}:\d{2}$/.test(v)],
];

/** Fusionne deux progressions sans rien perdre : meilleure XP et meilleur quiz, meilleur temps aux défis, tous les jours joués. */
function mergeProgress(a, b) {
  a = cleanProgress(a);
  b = cleanProgress(b);
  const pick = (x, y, better) => {
    const out = Object.assign({}, x);
    for (const [k, v] of Object.entries(y || {})) if (typeof v === 'number') out[k] = out[k] === undefined ? v : better(out[k], v);
    return out;
  };
  return {
    done: pick(a.done, b.done, Math.max),
    quiz: pick(a.quiz, b.quiz, Math.max),
    defis: pick(a.defis, b.defis, Math.min),
    days: [...new Set([...a.days, ...b.days])].sort(),
  };
}

async function syncDown() {
  if (!Account.sb || !Account.user) return;
  const { data, error } = await Account.sb.from('progress').select('data').eq('user_id', Account.user.id).maybeSingle();
  if (error) return toast(esc(t('site.sync_error', { msg: error.message })));
  const remote = (data && data.data) || {};
  const mine = localProgress();
  const moved = guestCount(mine, remote);
  const merged = mergeProgress(mine, remote);
  for (const k of SYNC_KEYS) localStorage.setItem('rouille.' + k, JSON.stringify(merged[k]));
  const extra = mergeExtra(mine.extra, remote.extra);
  for (const k of EXTRA_KEYS) if (extra[k]) localStorage.setItem('rouille.' + k, JSON.stringify(extra[k]));
  S.stats = staticStats();
  await syncUp();
  const after = local.get('after_login', '');
  localStorage.removeItem('rouille.after_login');
  if (/^#\/[\w/-]*$/.test(after) && location.hash !== after) location.hash = after;
  else if (!location.hash.startsWith('#/defi/')) route();
  toast(esc(moved ? t('site.guest_moved', { n: moved }) : t('site.synced')));
}

/** Nombre d'exercices, quiz et défis faits ici sans compte et pas encore sur le compte. */
function guestCount(mine, remote) {
  let n = 0;
  for (const k of ['done', 'quiz', 'defis']) {
    const theirs = (remote && remote[k]) || {};
    n += Object.keys(mine[k] || {}).filter((id) => !Object.prototype.hasOwnProperty.call(theirs, id)).length;
  }
  return n;
}

async function syncUp() {
  if (!Account.sb || !Account.user) return;
  const mine = localProgress();
  const { error } = await Account.sb.from('progress').upsert({ user_id: Account.user.id, data: { ...cleanProgress(mine), extra: cleanExtra(mine.extra) }, updated_at: new Date().toISOString() });
  if (!error) return;
  // Compte supprimé entre-temps (23503 : la ligne pointe vers un compte qui n'existe plus) → déconnexion.
  const alive = await accountAlive();
  if (alive && error.code !== '23503') toast(esc(t('site.sync_error', { msg: error.message })));
}

/**
 * Le compte existe-t-il toujours côté serveur ? Sinon (supprimé depuis le tableau de bord, par la tâche
 * RGPD ou depuis un autre appareil), on ferme la session ici et on vide ce navigateur.
 */
let lastAliveCheck = 0;
async function accountAlive() {
  if (!Account.sb || !Account.user) return false;
  lastAliveCheck = Date.now();
  const { data, error } = await Account.sb.auth.getUser();
  if (!error && data && data.user) return true;
  const status = error && error.status;
  if (!(status === 401 || status === 403 || status === 404 || (error && /not.?found|does not exist/i.test(error.message || '')))) return true; // hors ligne : on ne déconnecte pas
  clearTimeout(Account.timer);
  Account.user = null;
  Account.pseudo = '';
  await Account.sb.auth.signOut({ scope: 'local' }).catch(() => {});
  for (const k of SYNC_KEYS) localStorage.removeItem('rouille.' + k);
  S.stats = staticStats();
  toast(esc(t('site.account_gone')));
  renderHeader();
  route();
  return false;
}

// En revenant sur l'onglet, on revérifie (au plus une fois par minute).
document.addEventListener('visibilitychange', () => {
  if (document.visibilityState === 'visible' && Account.user && Date.now() - lastAliveCheck > 60000) accountAlive();
});

/**
 * Fait revérifier une réussite par le serveur (fonction Supabase « verify ») : il recolle les tests officiels,
 * passe par le Playground et, si tout passe, l'enregistre. C'est la seule source de l'XP du classement.
 * Sans compte ou sans fonction déployée : null, et rien ne change pour le joueur.
 */
async function verifyOnServer(body) {
  if (S.mode !== 'static' || !Account.sb || !Account.user || !Account.sb.functions) return null;
  try {
    const { data, error } = await Account.sb.functions.invoke('verify', { body: Object.assign({ lang: S.lang }, body) });
    return error ? null : data;
  } catch (_) {
    return null;
  }
}

/** Le serveur n'a pas compté la réussite : on le dit, pour ne pas laisser croire qu'elle compte au classement. */
function serverRefusedHtml(reason) {
  return '<div class="result warn server-no">' + esc(t(reason === 'tamper' || reason === 'macro' || reason === 'escape' ? 'site.server_tamper' : reason === 'hidden' ? 'site.server_hidden' : 'site.server_refused')) + '</div>';
}

/** Les réussites faites avant le classement vérifié : on renvoie au serveur le code gardé dans ce navigateur. */
async function pastTodo() {
  const { data, error } = await Account.sb.from('validations').select('item');
  if (error) return [];
  const have = new Set((data || []).map((r) => r.item));
  const done = local.get('done', {});
  return allExercises().filter((e) => done[e.id] !== undefined && !have.has('ex:' + e.id));
}
/** Le bouton n'apparaît que s'il reste des réussites de ce navigateur que le serveur n'a pas comptées. */
async function showPastSync() {
  const box = $('.rank-sync');
  if (!box || !Account.sb || !Account.user) return;
  const todo = await pastTodo();
  if (todo.length && $('.rank-sync')) box.hidden = false;
}
async function verifyPast(btn) {
  if (!Account.sb || !Account.user) return;
  const msg = $('.rank-sync-msg');
  btn.disabled = true;
  btn.setAttribute('aria-busy', 'true');
  const todo = await pastTodo();
  let ok = 0;
  let redo = 0;
  for (const [i, e] of todo.entries()) {
    if (msg) msg.textContent = t('site.rank_sync_run', { i: i + 1, n: todo.length });
    const key = e.kind === 'step' ? e.file : e.id;
    const langs = [S.lang, ...['fr', 'en'].filter((l) => l !== S.lang)];
    const lang = langs.find((l) => typeof local.get('draft.' + (l === 'fr' ? '' : l + '.') + key, null) === 'string');
    if (!lang) { redo++; continue; }
    const code = local.get('draft.' + (lang === 'fr' ? '' : lang + '.') + key, '');
    const r = await verifyOnServer({ action: 'check', kind: 'ex', id: e.id, lang, code, hint: !!local.get('hint.' + e.id, false), solution: !!local.get('solution.' + e.id, false) });
    if (r && r.valid) ok++;
    else redo++;
    await new Promise((res) => setTimeout(res, 2100)); // le serveur accepte 30 vérifications par minute
  }
  if (msg) msg.textContent = todo.length ? t('site.rank_sync_done', { ok, redo }) : t('site.rank_sync_none');
  btn.disabled = false;
  btn.removeAttribute('aria-busy');
  if (ok && location.hash === '#/classement') setTimeout(route, 2500);
}

/** Rejoindre ou quitter le classement (le pseudo et l'XP deviennent visibles, ou plus du tout). */
async function setRanking(on) {
  if (!Account.sb || !Account.user) return;
  if (!Account.pseudo) return openPseudo(false);
  const { error } = await Account.sb.from('profiles').update({ in_ranking: on }).eq('user_id', Account.user.id);
  if (error) return toast(esc(t('site.sync_error', { msg: error.message })));
  Account.ranking = on;
  toast(esc(t(on ? 'site.rank_joined' : 'site.rank_left')));
  if (location.hash === '#/profil' || location.hash === '#/classement') route();
}

function scheduleSync() {
  if (!Account.user) return;
  clearTimeout(Account.timer);
  Account.timer = setTimeout(syncUp, 1200);
}

function accountName(u) {
  if (Account.pseudo && u === Account.user) return Account.pseudo;
  const m = (u && u.user_metadata) || {};
  return m.full_name || m.user_name || m.preferred_username || m.name || (u && u.email) || '';
}

// Pseudo : demandé à la première connexion, modifiable depuis le profil.
// Il vit dans la table « profiles » ; si elle n'existe pas encore, on garde le nom du fournisseur.

function pseudoSuggestion(u) {
  const m = (u && u.user_metadata) || {};
  const raw = String(m.user_name || m.preferred_username || m.name || m.full_name || '');
  const s = raw.normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/[^A-Za-z0-9_-]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 20);
  return s.length >= 3 ? s : '';
}

async function loadProfile() {
  if (!Account.sb || !Account.user) return;
  const { data, error } = await Account.sb.from('profiles').select('*').eq('user_id', Account.user.id).maybeSingle();
  if (error) {
    Account.profiles = false;
    return;
  }
  Account.profiles = true;
  Account.pseudo = (data && typeof data.pseudo === 'string' && PSEUDO.test(data.pseudo)) ? data.pseudo : '';
  // null : la colonne n'existe pas encore (schéma pas mis à jour), le classement reste caché
  Account.ranking = data && typeof data.in_ranking === 'boolean' ? data.in_ranking : data ? null : false;
  renderHeader();
  if (location.hash === '#/profil' || location.hash === '#/classement') route();
  if (!Account.pseudo) openPseudo(true);
}

async function savePseudo(pseudo) {
  const row = { user_id: Account.user.id, pseudo, updated_at: new Date().toISOString() };
  const { error } = await Account.sb.from('profiles').upsert(row);
  if (!error) return '';
  if (error.code === '23505') return t('site.pseudo_taken');
  if (error.code === '23514') return t('site.pseudo_rule');
  return t('site.sync_error', { msg: error.message });
}

function openPseudo(first) {
  if (!Account.sb || !Account.user || !Account.profiles) return;
  let dlg = $('#pseudo');
  if (!dlg) {
    dlg = h('<dialog class="login" id="pseudo" aria-labelledby="pseudo-h"><form novalidate>' +
      '<h2 id="pseudo-h"></h2><p class="lead"></p>' +
      '<label class="field"><span>' + esc(t('site.pseudo_label')) + '</span>' +
      '<input name="pseudo" autocomplete="nickname" spellcheck="false" maxlength="20" required aria-describedby="pseudo-rule pseudo-err"></label>' +
      '<p class="note" id="pseudo-rule">' + esc(t('site.pseudo_rule')) + '</p>' +
      '<p class="form-err" id="pseudo-err" role="alert"></p>' +
      '<div class="login-actions"><button class="btn primary" type="submit">' + esc(t('site.pseudo_save')) + '</button>' +
      '<button class="btn small" type="button" data-close>' + esc(t('site.login_close')) + '</button></div></form></dialog>');
    document.body.appendChild(dlg);
    const form = dlg.querySelector('form');
    const err = dlg.querySelector('.form-err');
    dlg.querySelector('[data-close]').addEventListener('click', () => dlg.close());
    form.addEventListener('submit', async (e) => {
      e.preventDefault();
      const pseudo = form.pseudo.value.trim();
      if (!PSEUDO.test(pseudo)) { err.textContent = t('site.pseudo_rule'); form.pseudo.focus(); return; }
      const btn = form.querySelector('[type=submit]');
      btn.disabled = true;
      err.textContent = '';
      const msg = await savePseudo(pseudo);
      btn.disabled = false;
      if (msg) { err.textContent = msg; form.pseudo.focus(); return; }
      Account.pseudo = pseudo;
      dlg.close();
      toast(esc(t('site.pseudo_saved', { pseudo })));
      renderHeader();
      if (location.hash === '#/profil') route();
    });
  }
  if (dlg.open) return;
  dlg.querySelector('h2').textContent = t(first ? 'site.pseudo_first_title' : 'site.pseudo_title');
  dlg.querySelector('.lead').textContent = t(first ? 'site.pseudo_first_line' : 'site.pseudo_line');
  dlg.querySelector('[data-close]').textContent = t(first ? 'site.pseudo_later' : 'site.login_close');
  dlg.querySelector('.form-err').textContent = '';
  dlg.querySelector('input').value = Account.pseudo || pseudoSuggestion(Account.user);
  dlg.showModal();
  dlg.querySelector('input').select();
}

// Suppression du compte : la fonction SQL delete_my_account() efface la personne connectée,
// sa progression et son profil (cascade). On vide aussi ce navigateur.

function openDeleteAccount() {
  if (!Account.sb || !Account.user) return;
  let dlg = $('#delete-account');
  if (!dlg) {
    dlg = h('<dialog class="login danger-zone" id="delete-account" aria-labelledby="del-h"><form novalidate>' +
      '<h2 id="del-h">' + esc(t('site.delete_title')) + '</h2><p class="lead">' + esc(t('site.delete_line')) + '</p>' +
      '<label class="field"><span></span><input name="confirm" autocomplete="off" spellcheck="false" aria-describedby="del-err"></label>' +
      '<p class="form-err" id="del-err" role="alert"></p>' +
      '<div class="login-actions"><button class="btn danger" type="submit" disabled>' + esc(t('site.delete_go')) + '</button>' +
      '<button class="btn small" type="button" data-close>' + esc(t('site.delete_cancel')) + '</button></div></form></dialog>');
    document.body.appendChild(dlg);
    const form = dlg.querySelector('form');
    const go = form.querySelector('[type=submit]');
    const err = dlg.querySelector('.form-err');
    dlg.querySelector('[data-close]').addEventListener('click', () => dlg.close());
    form.confirm.addEventListener('input', () => { go.disabled = form.confirm.value.trim() !== dlg.dataset.word; });
    form.addEventListener('submit', async (e) => {
      e.preventDefault();
      if (form.confirm.value.trim() !== dlg.dataset.word) return;
      go.disabled = true;
      err.textContent = '';
      const { error } = await Account.sb.rpc('delete_my_account');
      if (error) {
        go.disabled = false;
        err.textContent = error.code === 'PGRST202' ? t('site.delete_unavailable') : t('site.sync_error', { msg: error.message });
        return;
      }
      clearTimeout(Account.timer);
      await Account.sb.auth.signOut({ scope: 'local' }).catch(() => {});
      Account.user = null;
      Account.pseudo = '';
      for (const k of Object.keys(localStorage)) if (k.startsWith('rouille.')) localStorage.removeItem(k);
      S.stats = staticStats();
      dlg.close();
      toast(esc(t('site.delete_done')));
      renderHeader();
      location.hash = '#/';
      route();
    });
  }
  const word = Account.pseudo || t('site.delete_word');
  dlg.dataset.word = word;
  dlg.querySelector('.field span').textContent = t('site.delete_type', { word });
  dlg.querySelector('input').value = '';
  dlg.querySelector('[type=submit]').disabled = true;
  dlg.querySelector('.form-err').textContent = '';
  dlg.showModal();
}
function accountProvider(u) {
  const p = (u && u.app_metadata && u.app_metadata.provider) || '';
  return { github: 'GitHub', discord: 'Discord' }[p] || p;
}

function openLogin(then) {
  let dlg = $('#login');
  if (!dlg) {
    dlg = h('<dialog class="login" id="login" aria-labelledby="login-h"><form method="dialog">' +
      '<h2 id="login-h">' + esc(t('site.login_title')) + '</h2><p class="lead">' + esc(t('site.login_line')) + '</p>' +
      '<div class="login-actions"><button class="btn primary" value="github">' + esc(t('site.login_github')) + '</button>' +
      '<button class="btn" value="discord">' + esc(t('site.login_discord')) + '</button></div>' +
      '<p class="login-transfer" hidden></p>' +
      '<p class="note">' + esc(t('site.login_note')) + ' <a href="#/confidentialite">' + esc(t('site.login_privacy')) + '</a></p>' +
      '<div class="login-guest"><p>' + esc(t('site.guest_line')) + '</p><button class="btn small" value="guest">' + esc(t('site.guest_continue')) + '</button></div>' +
      '<button class="btn small login-close" value="">' + esc(t('site.login_close')) + '</button></form></dialog>');
    document.body.appendChild(dlg);
    $('.note a', dlg).addEventListener('click', () => { dlg.dataset.then = ''; dlg.close(); });
    dlg.addEventListener('close', async () => {
      const provider = dlg.returnValue;
      const then = dlg.dataset.then || '';
      dlg.dataset.then = '';
      if (provider === 'guest') {
        local.set('guest', true);
        toast(esc(t('site.guest_on')));
        renderHeader();
        if (then) location.hash = then;
        return;
      }
      if (!provider || !Account.sb) {
        if (then) location.hash = then;
        return;
      }
      if (then) local.set('after_login', then);
      local.set('guest', false);
      const { error } = await Account.sb.auth.signInWithOAuth({ provider, options: { redirectTo: location.origin + location.pathname } });
      if (error) toast(esc(t('site.sync_error', { msg: error.message })));
    });
  }
  dlg.returnValue = '';
  dlg.dataset.then = then || '';
  const n = guestCount(localProgress(), {});
  const note = $('.login-transfer', dlg);
  note.hidden = !n;
  note.textContent = n ? t('site.login_transfer', { n }) : '';
  dlg.showModal();
}

async function logout() {
  if (!Account.sb) return;
  clearTimeout(Account.timer);
  await syncUp();
  await Account.sb.auth.signOut();
  Account.user = null;
  Account.pseudo = '';
  // La progression est sur le compte : ce navigateur repart de zéro (pas de mélange entre comptes).
  for (const k of SYNC_KEYS) localStorage.removeItem('rouille.' + k);
  S.stats = staticStats();
  renderHeader();
  route();
}

function accountSection() {
  if (S.mode !== 'static') return '';
  if (!Account.user) {
    const canLogin = accountEnabled() && Account.sb;
    return '<div class="well account"><div><h2>' + esc(t('site.guest_title')) + '</h2><p>' + esc(t('site.guest_line')) + '</p></div>' +
      '<div class="account-actions">' +
      (canLogin ? '<button class="btn small primary" type="button" data-login>' + esc(t('site.guest_save_account')) + '</button>' : '') +
      '<button class="btn small" type="button" data-export>' + esc(t('site.guest_export')) + '</button>' +
      '<label class="btn small file-btn"><input type="file" accept="application/json,.json" data-import>' + esc(t('site.guest_import')) + '</label></div>' +
      '<details class="account-danger"><summary>' + esc(t('site.guest_reset')) + '</summary>' +
      '<p>' + esc(t('site.guest_reset_intro')) + '</p>' +
      '<button class="btn small danger" type="button" data-reset>' + esc(t('site.guest_reset')) + '</button></details></div>';
  }
  const u = Account.user;
  const avatar = u.user_metadata && u.user_metadata.avatar_url;
  return '<div class="well account">' + (avatar ? '<img src="' + esc(avatar) + '" alt="" width="56" height="56">' : '') +
    '<div><h2>' + esc(accountName(u)) + '</h2><p>' + esc(t('site.account_as', { provider: accountProvider(u) })) + '</p></div>' +
    '<div class="account-actions">' +
    (Account.profiles ? '<button class="btn small" type="button" data-pseudo>' + esc(t('site.pseudo_change')) + '</button>' : '') +
    '<button class="btn small" type="button" data-export>' + esc(t('site.guest_export')) + '</button>' +
    '<button class="btn small" type="button" data-logout>' + esc(t('site.logout')) + '</button></div>' +
    (Account.ranking !== null && Account.pseudo ? '<div class="account-rank"><p>' + esc(t(Account.ranking ? 'site.rank_profile_on' : 'site.rank_profile_off')) + '</p>' +
      '<button class="btn small" type="button" data-rank="' + (Account.ranking ? 'off' : 'on') + '">' + esc(t(Account.ranking ? 'site.rank_leave' : 'site.rank_join')) + '</button>' +
      '<a class="btn small" href="#/classement">' + esc(t('site.rank_see')) + '</a></div>' : '') +
    '<details class="account-danger"><summary>' + esc(t('site.delete_section')) + '</summary>' +
    '<p>' + esc(t('site.delete_intro')) + '</p>' +
    '<button class="btn small danger" type="button" data-delete-account>' + esc(t('site.delete_open')) + '</button></details></div>';
}

// Mode invité : tout reste dans ce navigateur (localStorage, clés « rouille.* »). Sauvegarde exportable en JSON.

function guestKeys() {
  return Object.keys(localStorage).filter((k) => k.startsWith('rouille.') && k !== 'rouille.guest');
}

function exportProgress() {
  const data = {};
  for (const k of guestKeys()) data[k.slice(8)] = local.get(k.slice(8), null);
  const blob = new Blob([JSON.stringify({ app: 'rouille-academy', version: 1, saved: new Date().toISOString(), data }, null, 2)], { type: 'application/json' });
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = 'rouille-academy-progression-' + dayKey(new Date()) + '.json';
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}

async function importProgress(file) {
  let save;
  try {
    save = JSON.parse(await file.text());
  } catch (_) { save = null; }
  if (!save || save.app !== 'rouille-academy' || typeof save.data !== 'object' || !save.data) return toast(esc(t('site.guest_bad_file')));
  const merged = mergeProgress(localProgress(), {
    done: save.data.done || {}, quiz: save.data.quiz || {}, defis: save.data.defis || {}, days: Array.isArray(save.data.days) ? save.data.days : [],
  });
  for (const k of SYNC_KEYS) local.set(k, merged[k]);
  for (const [k, v] of Object.entries(save.data)) {
    if (IMPORT_EXTRA.some(([re, ok]) => re.test(k) && ok(v)) && local.get(k, undefined) === undefined) local.set(k, v);
  }
  S.stats = staticStats();
  toast(esc(t('site.guest_imported')));
  renderHeader();
  route();
}

function resetProgress() {
  if (!confirm(t('site.guest_reset_confirm'))) return;
  for (const k of guestKeys()) localStorage.removeItem(k);
  S.stats = staticStats();
  renderHeader();
  route();
}

document.addEventListener('click', (e) => {
  if (e.target.closest('[data-start]') && accountEnabled() && Account.sb && !Account.user && !local.get('guest', false)) {
    e.preventDefault();
    openLogin('#/parcours');
  } else if (e.target.closest('[data-login]')) openLogin();
  else if (e.target.closest('[data-logout]')) logout();
  else if (e.target.closest('[data-pseudo]')) openPseudo(false);
  else if (e.target.closest('[data-rank]')) setRanking(e.target.closest('[data-rank]').dataset.rank === 'on');
  else if (e.target.closest('[data-rank-sync]')) verifyPast(e.target.closest('[data-rank-sync]'));
  else if (e.target.closest('[data-delete-account]')) openDeleteAccount();
  else if (e.target.closest('[data-vscode]')) openVscodeHelp();
  else if (e.target.closest('[data-export]')) exportProgress();
  else if (e.target.closest('[data-reset]')) resetProgress();
});
document.addEventListener('change', (e) => {
  const input = e.target.closest('[data-import]');
  if (input && input.files && input.files[0]) importProgress(input.files[0]).finally(() => { input.value = ''; });
});

function allExercises() {
  const out = [];
  for (const ch of S.course.chapters) for (const e of ch.exercises || []) out.push(Object.assign({ chapter: ch.id }, e));
  return out;
}
/**
 * Les niveaux du cours, sans la Saison 2 : la fin du parcours, le diplôme et les badges se comptent sur eux.
 * La Saison 2 (projets ouverts, après la fin) rapporte de l'XP sans « défaire » un cours fini.
 */
function isSeason2(chapterId) {
  const ch = S.course.chapters.find((c) => c.id === chapterId);
  return !!ch && ch.season === 2;
}
function courseExercises() {
  return allExercises().filter((e) => !isSeason2(e.chapter));
}
function isDone(id) {
  if (S.mode === 'static') return !!local.get('done', {})[id];
  return !!(S.stats && S.stats.progress && S.stats.progress.done && S.stats.progress.done[id]);
}

// Progression du mode statique (localStorage) : mêmes règles d'XP et de niveaux que la CLI.
const LEVELS = [0, 40, 100, 180, 280, 400, 550, 720, 900, 1100];
function dayKey(d) {
  return d.getFullYear() + '-' + String(d.getMonth() + 1).padStart(2, '0') + '-' + String(d.getDate()).padStart(2, '0');
}
/**
 * Les badges en ligne : les mêmes règles que la CLI (rouille/src/progress.rs).
 */
function staticBadges(done, quiz, defis, streak) {
  const playable = courseExercises();
  const isOk = (e) => done[e.id] !== undefined;
  const n = playable.filter(isOk).length;
  // Sans indice ni solution : l'XP complète a été gagnée.
  const clean = playable.filter((e) => isOk(e) && done[e.id] >= (e.difficulty || 1) * 10).length;
  const chapterDone = (id) => {
    const ch = S.course.chapters.find((c) => c.id === id);
    return !!ch && (ch.exercises || []).length > 0 && ch.exercises.every(isOk);
  };
  const projectIds = projects().map((c) => c.id);
  const quizChapters = S.course.chapters.filter((c) => (c.quiz || []).length);
  const perfect = (c) => quiz[c.id] !== undefined && quiz[c.id] >= c.quiz.length;
  const defs = S.course.defis || [];
  const rules = [
    ['first_step', n >= 1],
    ['five', n >= 5],
    ['twenty', n >= 20],
    ['clean10', clean >= 10],
    ['owner', chapterDone('ownership') && chapterDone('emprunts')],
    ['traits', chapterDone('traits') && chapterDone('generiques')],
    ['lifetimes', chapterDone('lifetimes')],
    ['fearless', chapterDone('concurrence')],
    ['builder', projectIds.some(chapterDone)],
    ['architect', projectIds.length > 0 && projectIds.every(chapterDone)],
    ['quiz1', quizChapters.some(perfect)],
    ['quiz_all', quizChapters.length > 0 && quizChapters.every(perfect)],
    ['defi1', defs.some((d) => defis[d.id] !== undefined)],
    ['speed', defs.some((d) => defis[d.id] !== undefined && defis[d.id] <= d.time / 2)],
    ['streak3', streak >= 3],
    ['streak7', streak >= 7],
    ['complete', n > 0 && n === playable.length],
  ];
  return rules.map(([id, unlocked]) => ({ id, unlocked, name: t('badge.' + id + '.name'), desc: t('badge.' + id + '.desc') }));
}

/** XP des défis en ligne, calculée depuis les meilleurs temps (mêmes règles que la CLI). */
function defiXp(best) {
  return (S.course.defis || []).reduce((sum, d) => {
    if (best[d.id] === undefined) return sum;
    return sum + (d.difficulty || 1) * (best[d.id] <= d.time ? 15 : 5);
  }, 0);
}

/** Les badges débloqués entre deux états des stats (pour les annoncer). */
function newBadges(before, after) {
  const had = new Set(((before && before.badges) || []).filter((b) => b.unlocked).map((b) => b.id));
  return ((after && after.badges) || []).filter((b) => b.unlocked && !had.has(b.id));
}

/** Les stats du joueur en ligne ; null s'il n'a encore rien fait, sauf avec `always` (le profil part de zéro). */
function staticStats(always) {
  const done = local.get('done', {});
  const quiz = local.get('quiz', {});
  const ids = Object.keys(done);
  // un défi réussi compte aussi : sans lui, un premier défi avant tout exercice laissait les stats vides
  if (!always && !ids.length && !Object.keys(quiz).length && !Object.keys(local.get('defis', {})).length) return null;
  const xp = ids.reduce((s, id) => s + (done[id] || 0), 0) + Object.values(quiz).reduce((s, n) => s + n * 5, 0) +
    defiXp(local.get('defis', {}));
  let level = 0;
  while (level + 1 < LEVELS.length && xp >= LEVELS[level + 1]) level++;
  const days = new Set(local.get('days', []));
  const d = new Date();
  if (!days.has(dayKey(d))) d.setDate(d.getDate() - 1);
  let streak = 0;
  while (days.has(dayKey(d))) { streak++; d.setDate(d.getDate() - 1); }
  const all = courseExercises();
  const playable = all;
  const next = all.find((e) => e.kind !== 'step' && !done[e.id]);
  const total = {};
  for (const ch of S.course.chapters) total[ch.id] = (ch.quiz || []).length;
  return {
    xp, level, level_title: t('level.' + level), level_xp: LEVELS[level], next_xp: LEVELS[level + 1],
    done: playable.filter((e) => done[e.id] !== undefined).length, total: playable.length, streak, next: next && next.id,
    badges: staticBadges(done, quiz, local.get('defis', {}), streak),
    progress: { done, defis: local.get('defis', {}), quiz: Object.fromEntries(Object.entries(quiz).map(([id, best]) => [id, { best, total: total[id] || best }])) },
  };
}
/**
 * Gel de série : réussir un défi en gagne un (deux au plus, un par jour). Au démarrage, si des jours manquent
 * depuis la dernière partie et qu'il y a assez de gels, ils les couvrent : la série continue. Les jours gelés
 * rejoignent « days » (synchronisé avec le compte) ; le stock de gels reste dans ce navigateur.
 */
const FREEZE_MAX = 2;
function freezeState() {
  const f = local.get('freeze', {});
  return { n: Math.max(0, Math.min(FREEZE_MAX, Number(f.n) || 0)), earned: typeof f.earned === 'string' ? f.earned : '', used: Array.isArray(f.used) ? f.used : [] };
}
function earnFreeze() {
  const f = freezeState();
  const today = dayKey(new Date());
  if (f.earned === today || f.n >= FREEZE_MAX) return false;
  local.set('freeze', { ...f, n: f.n + 1, earned: today });
  return true;
}
/** Couvre les jours manqués avec des gels ; renvoie le nombre de jours sauvés. */
function applyFreezes() {
  const f = freezeState();
  const days = new Set(local.get('days', []));
  if (!f.n || !days.size) return 0;
  const d = new Date();
  d.setDate(d.getDate() - 1);
  const missed = [];
  while (!days.has(dayKey(d)) && missed.length <= f.n) { missed.push(dayKey(d)); d.setDate(d.getDate() - 1); }
  if (!missed.length || missed.length > f.n || !days.has(dayKey(d))) return 0;
  missed.forEach((k) => days.add(k));
  local.set('days', [...days].sort());
  local.set('freeze', { ...f, n: f.n - missed.length, used: f.used.concat(missed).slice(-30) });
  return missed.length;
}

function staticDone(e, hintUsed, solutionSeen) {
  const prev = S.stats || staticStats(true);
  const done = local.get('done', {});
  if (done[e.id] !== undefined) return 0;
  const base = (e.difficulty || 1) * 10;
  const xp = solutionSeen ? 2 : hintUsed ? Math.floor((base * 3) / 4) : base;
  done[e.id] = xp;
  local.set('done', done);
  const days = new Set(local.get('days', []));
  days.add(dayKey(new Date()));
  local.set('days', [...days]);
  S.stats = staticStats();
  return { xp_gained: xp, level_up: S.stats.level > prev.level, stats: S.stats, new_badges: newBadges(prev, S.stats) };
}

// ------------------------------------------------------------------ coloration syntaxique Rust

const KW = new Set(('as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while').split(' '));
const TY = new Set('i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 bool char str String Vec Option Result Some None Ok Err Box Rc Arc RefCell Cell Mutex HashMap HashSet'.split(' '));
function highlight(code) {
  const re = /(\/\/[^\n]*|\/\*[\s\S]*?\*\/)|(b?r#*"[\s\S]*?"#*|b?"(?:\\.|[^"\\])*")|('(?:\\.|[^'\\])'(?!\w))|('[a-z_]\w*)|(\b\d[\d_]*(?:\.\d+)?(?:[iuf]\d+|usize|isize)?\b)|(\b[a-z_]\w*!)|(\b[A-Za-z_]\w*\b)/g;
  let out = '';
  let last = 0;
  let m;
  while ((m = re.exec(code))) {
    out += esc(code.slice(last, m.index));
    const tok = esc(m[0]);
    if (m[1]) out += '<span class="c">' + tok + '</span>';
    else if (m[2] || m[3]) out += '<span class="s">' + tok + '</span>';
    else if (m[4]) out += '<span class="l">' + tok + '</span>';
    else if (m[5]) out += '<span class="n">' + tok + '</span>';
    else if (m[6]) out += '<span class="m">' + tok + '</span>';
    else if (KW.has(m[7])) out += '<span class="k">' + tok + '</span>';
    else if (TY.has(m[7]) || /^[A-Z]/.test(m[7])) out += '<span class="t">' + tok + '</span>';
    else out += tok;
    last = re.lastIndex;
  }
  return out + esc(code.slice(last));
}

// ------------------------------------------------------------------ mini Markdown

function inline(s) {
  const codes = [];
  s = s.replace(/`([^`]+)`/g, (_, c) => { codes.push(c); return '\u0000' + (codes.length - 1) + '\u0000'; });
  s = esc(s)
    .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
    .replace(/(^|[^*])\*([^*\s][^*]*)\*/g, '$1<em>$2</em>')
    .replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, txt, url) => {
      const safe = /^(https?:|#|\.{0,2}\/)/.test(url) ? url : '#';
      return '<a href="' + safe + '" target="' + (safe.startsWith('http') ? '_blank' : '_self') + '" rel="noopener">' + txt + '</a>';
    });
  return s.replace(/\u0000(\d+)\u0000/g, (_, i) => '<code>' + esc(codes[+i]) + '</code>');
}
function markdown(src) {
  const lines = src.replace(/\r/g, '').split('\n');
  let html = '';
  let i = 0;
  while (i < lines.length) {
    const l = lines[i];
    if (/^```/.test(l)) {
      const buf = [];
      i++;
      while (i < lines.length && !/^```/.test(lines[i])) buf.push(lines[i++]);
      i++;
      html += '<pre class="code"><code>' + highlight(buf.join('\n')) + '</code></pre>';
    } else if (/^#{1,4} /.test(l)) {
      const n = l.match(/^#+/)[0].length;
      html += '<h' + n + '>' + inline(l.slice(n + 1).replace(PICTO, '').trim()) + '</h' + n + '>';
      i++;
    } else if (/^> ?/.test(l)) {
      const buf = [];
      while (i < lines.length && /^> ?/.test(lines[i])) buf.push(lines[i++].replace(/^> ?/, ''));
      html += '<blockquote>' + markdown(buf.join('\n')) + '</blockquote>';
    } else if (/^\s*[-*] /.test(l)) {
      html += '<ul>';
      while (i < lines.length && /^\s*[-*] /.test(lines[i])) html += '<li>' + inline(lines[i++].replace(/^\s*[-*] /, '')) + '</li>';
      html += '</ul>';
    } else if (/^\d+\. /.test(l)) {
      html += '<ol>';
      while (i < lines.length && /^\d+\. /.test(lines[i])) html += '<li>' + inline(lines[i++].replace(/^\d+\. /, '')) + '</li>';
      html += '</ol>';
    } else if (/^\|/.test(l)) {
      const rows = [];
      while (i < lines.length && /^\|/.test(lines[i])) rows.push(lines[i++]);
      const cells = (r) => r.replace(/^\||\|$/g, '').split('|').map((c) => c.trim());
      html += '<table><tr>' + cells(rows[0]).map((c) => '<th>' + inline(c) + '</th>').join('') + '</tr>';
      for (const r of rows.slice(2)) html += '<tr>' + cells(r).map((c) => '<td>' + inline(c) + '</td>').join('') + '</tr>';
      html += '</table>';
    } else if (/^---+$/.test(l)) {
      html += '<hr>';
      i++;
    } else if (!l.trim()) {
      i++;
    } else {
      const buf = [];
      while (i < lines.length && lines[i].trim() && !/^(```|#{1,4} |> ?|\s*[-*] |\d+\. |\|)/.test(lines[i])) buf.push(lines[i++]);
      html += '<p>' + inline(buf.join(' ')) + '</p>';
    }
  }
  return html;
}

// ------------------------------------------------------------------ langues

// Les langues du cours en ligne (un dossier course/<code>/ chacune).
// [code, nom, abréviation, action] : le nom et l'action sont écrits dans la langue visée,
// pour qu'on reconnaisse sa langue même sans lire celle du site.
const LANGS = [['fr', 'Français', 'FR', 'Passer le site en français'], ['en', 'English', 'EN', 'Switch the site to English']];

/** Le bouton de l'en-tête : propose l'autre langue (la suivante s'il y en a plus de deux). */
function langButton() {
  const i = LANGS.findIndex(([c]) => c === S.lang);
  const [code, name, short, action] = LANGS[(i + 1) % LANGS.length];
  return '<button type="button" class="lang-btn" lang="' + code + '" data-lang="' + code + '" aria-label="' + esc(action) + '" title="' + esc(action) + '">' +
    '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c2.5 2.6 3.8 5.6 3.8 9s-1.3 6.4-3.8 9c-2.5-2.6-3.8-5.6-3.8-9s1.3-6.4 3.8-9z"/></svg>' +
    '<span class="long">' + esc(name) + '</span><span class="short" aria-hidden="true">' + esc(short) + '</span></button>';
}

/** Langue du site en ligne : le choix enregistré, sinon celle du navigateur, sinon le français. */
function pickLang() {
  const saved = local.get('lang', '');
  if (LANGS.some(([c]) => c === saved)) return saved;
  const nav = (navigator.languages || [navigator.language || '']).map((l) => String(l).slice(0, 2).toLowerCase());
  const hit = nav.find((l) => LANGS.some(([c]) => c === l));
  return hit || 'fr';
}

async function setLang(code) {
  if (code === S.lang) return;
  if (S.mode === 'local') {
    try {
      await post('/api/lang/' + encodeURIComponent(code));
    } catch (err) {
      toast(esc(err.message));
      return;
    }
  } else {
    local.set('lang', code);
  }
  location.reload();
}

/** Fichier d'exercice : la version traduite (course/<langue>/…) si elle existe, sinon l'originale. */
async function exerciseSource(file) {
  if (S.lang !== 'fr') {
    const r = await fetch(asset('course/' + S.lang + '/' + file), FRESH);
    if (r.ok) return r.text();
  }
  const r = await fetch(asset(file), FRESH);
  if (!r.ok) throw new Error(file + ' : ' + r.status);
  return r.text();
}

// ------------------------------------------------------------------ chargement

async function boot() {
  try {
    // Le serveur local (cargo rouille site) n'existe que sur cette machine : en ligne, pas la peine de le chercher.
    if (!['localhost', '127.0.0.1'].includes(location.hostname)) throw new Error('static');
    const st = await getJSON('/api/state');
    Object.assign(S, { mode: 'local', lang: st.lang, course: st.course, ui: st.ui, stats: st.stats, root: st.root });
  } catch (_) {
    S.mode = 'static';
    S.lang = pickLang();
    // en ligne : les quatre fichiers du cours d'un coup, plus en deux vagues
    const base = 'course/' + S.lang + '/';
    [S.course, S.ui, S.errors, S.lints] = await Promise.all([
      getJSON(asset(base + 'course.json')), getJSON(asset(base + 'ui.json')),
      getJSON(asset(base + 'errors.json')).catch(() => ({})), getJSON(asset(base + 'lints.json')).catch(() => []),
    ]);
    S.frozen = applyFreezes();
    S.stats = staticStats();
  }
  if (S.mode === 'local') {
    const base = 'course/' + S.lang + '/';
    [S.errors, S.lints] = await Promise.all([
      getJSON(base + 'errors.json').catch(() => ({})),
      getJSON(base + 'lints.json').catch(() => []),
    ]);
  }
  document.documentElement.lang = S.lang;
  trackHeader();
  document.title = t('site.doc_title');
  for (const [sel, key] of [['meta[name=description]', 'site.doc_desc'], ['meta[property="og:title"]', 'site.doc_title'], ['meta[property="og:description"]', 'site.doc_desc']]) {
    const m = document.querySelector(sel);
    if (m) m.setAttribute('content', t(key));
  }
  $('.skip').textContent = t('site.skip');
  $('.brand').setAttribute('aria-label', t('site.brand_home'));
  renderFooter();
  window.addEventListener('hashchange', () => { if (!stayInChapter()) route(); });
  // la connexion aux comptes démarre avant la première page : le classement l'attend
  Account.ready = accountInit();
  route();
}

function rewards(r, quiet) {
  // quiet : l'écran de victoire affiche déjà l'XP et le passage de niveau.
  if (r.xp_gained && !quiet) { toast('<b>+' + r.xp_gained + ' XP</b>'); sfx('coin', 0.35); }
  if (r.level_up && r.stats && !quiet) {
    toast(esc(t('level_up', { n: r.stats.level, title: r.stats.level_title })), 6000);
    confetti();
    sfx('level', 0.6);
  }
  (r.new_badges || []).forEach((b, i) => {
    toast('<b>' + esc(b.name) + '</b><br><small>' + esc(b.desc) + '</small>', 6000);
    sfx('badge', 1 + i * 0.4);
  });
  if (r.stats) S.stats = r.stats;
  renderHeader();
}

// ------------------------------------------------------------------ en-tête, pied de page, routes

const NAV = [
  ['#/parcours', 'site.nav.path'],
  ['#/bug', 'site.nav.bug'],
  ['#/defis', 'site.nav.defis'],
  ['#/playground', 'site.nav.playground'],
  ['#/erreurs', 'site.nav.errors'],
  ['#/classement', 'site.nav.ranking'],
];

/**
 * Sur mobile, la navigation défile : l'onglet actif vient à l'écran, et un fondu sur le bord
 * montre qu'il reste des liens de ce côté-là.
 */
/**
 * L'en-tête passe sur deux lignes quand la navigation ne tient plus à côté des pastilles (compte, invité,
 * Connexion, langue : la place prise varie). On mesure sur une ligne, puis on décide.
 */
function fitHeader() {
  const row = $('.top-in');
  const nav = $('#nav');
  if (!row || !nav) return;
  row.classList.remove('stack');
  if (getComputedStyle(row).flexWrap === 'wrap') return; // petit écran : deux lignes d'office
  if (nav.scrollWidth > nav.clientWidth + 1) row.classList.add('stack');
}
if ('ResizeObserver' in window) new ResizeObserver(() => fitHeader()).observe(document.documentElement);

function navEdges() {
  fitHeader();
  const nav = $('#nav');
  const cur = $('[aria-current="page"]', nav);
  if (cur && nav.scrollWidth > nav.clientWidth) nav.scrollLeft = cur.offsetLeft - (nav.clientWidth - cur.offsetWidth) / 2;
  const edges = () => {
    nav.classList.toggle('more-right', nav.scrollLeft + nav.clientWidth < nav.scrollWidth - 2);
    nav.classList.toggle('more-left', nav.scrollLeft > 2);
  };
  edges();
  if (!nav.dataset.edges) {
    nav.dataset.edges = '1';
    nav.addEventListener('scroll', edges, { passive: true });
    window.addEventListener('resize', edges);
  }
}

/** Les liens de la navigation (et du pied de page) : le classement n'existe qu'avec les comptes. */
function navItems() {
  return NAV.filter(([href]) => href !== '#/classement' || accountEnabled());
}

let lastXp = null;
/** Hauteur de l'en-tête collant, pour placer la bannière du chapitre juste dessous. */
function trackHeader() {
  const top = $('.top');
  if (!top || !window.ResizeObserver) return;
  new ResizeObserver(() => document.documentElement.style.setProperty('--top-h', top.offsetHeight + 'px')).observe(top);
}

let lastHash = '';
function renderHeader() {
  const cur = location.hash || '#/';
  const active = (href) => cur === href || cur.startsWith(href + '/') || (href === '#/defis' && (cur.startsWith('#/defi/') || cur === '#/golf')) || (href === '#/parcours' && cur.startsWith('#/c/'));
  $('#nav').innerHTML = navItems()
    .map(([href, key]) => '<a href="' + href + '"' + (active(href) ? ' aria-current="page"' : '') + '>' + esc(t(key)) + '</a>')
    .join('');
  navEdges();
  const s = S.stats;
  const user = Account.user;
  const guest = S.mode === 'static' && !user;
  const canLogin = accountEnabled() && Account.sb && !user;
  const prof = s || S.mode === 'static' ? ' href="#/profil"' : '';
  // tip : l'infobulle ; pour l'XP elle sert aussi de nom accessible (elle contient le texte visible)
  const chip = (cls, href, tip, text, named) => '<a class="chip ' + cls + '"' + href + (tip ? ' title="' + esc(tip) + '"' : '') +
    (named ? ' aria-label="' + esc(tip) + '"' : '') + '>' + text + '</a>';
  // Le nom se replie en icône sur petit écran (le profil reste à un clic) ; le nom accessible garde tout.
  const who = (cls, name) => chip(cls, prof, t('site.profile') + ' : ' + name, PERSON + '<span class="chip-txt">' + esc(name) + '</span>', true);
  // la série : une flamme qui grandit (1, 3, 7 jours) ; en pointillés si on n'a pas encore joué aujourd'hui
  const streak = s ? s.streak || 0 : 0;
  const playedToday = S.mode !== 'static' || local.get('days', []).includes(dayKey(new Date()));
  const flame = streak > 0 ? chip('streak f' + (streak >= 7 ? 3 : streak >= 3 ? 2 : 1) + (playedToday ? '' : ' risk'), prof,
    t(playedToday ? 'streak.tip' : 'streak.tip_risk', { n: streak }) + (S.mode === 'static' ? ' ' + t('streak.tip_freeze', { n: freezeState().n, max: FREEZE_MAX }) : ''),
    FLAME + '<span>' + streak + '</span>', true) : '';
  $('#me').innerHTML = flame + (user ? who('who', accountName(user)) : '') +
    (guest ? who('guest', t('site.guest')) : '') +
    (s ? chip('xp' + (lastXp !== null && s.xp > lastXp ? ' bump' : ''), accountEnabled() ? ' href="#/classement"' : prof,
        t('level') + ' ' + s.level + ', ' + s.xp + ' XP' + (accountEnabled() ? ', ' + t('site.rank_title') : ''), s.xp + ' XP', true) : '');
  lastXp = s ? s.xp : null;
  // Ferris mue avec la série : rouille, puis cuivre (3 jours), puis or (7) ; il s'endort si on n'a pas joué aujourd'hui
  const brand = $('.brand');
  if (brand) {
    brand.dataset.shell = streak >= 7 ? 'gold' : streak >= 3 ? 'copper' : streak >= 1 ? 'rust' : '';
    brand.classList.toggle('asleep', streak > 0 && !playedToday);
    brand.title = streak > 0 ? t(playedToday ? 'crab.awake' : 'crab.asleep') : '';
    const w = wearOn();
    const old = $('.wear', brand);
    if (old) old.remove();
    if (w) brand.querySelector('svg').insertAdjacentHTML('afterend', wearSvg(w));
  }
  if (S.frozen) {
    toast('<b>' + esc(t('streak.saved', { n: S.frozen })) + '</b>', 6000);
    S.frozen = 0;
  }
  // une autre page : le panneau des notifications se referme
  if ($('#notif') && lastHash !== cur) $('#notif').classList.remove('open');
  lastHash = cur;
  renderNotif();
  $('#acct').innerHTML = canLogin && !local.get('guest', false) ? '<button class="lang-btn acct-btn" type="button" data-login>' + esc(t('site.login')) + '</button>' : '';
  const lang = $('#lang');
  requestAnimationFrame(fitHeader);
  if (lang && !lang.firstChild) {
    // Sur grand écran les trois boutons sont à plat ; sur téléphone ils passent dans le menu « Réglages ».
    lang.innerHTML = '<button type="button" class="lang-btn lang-more" aria-expanded="false" aria-controls="lang-menu" aria-label="' + esc(t('site.settings')) + '" title="' + esc(t('site.settings')) + '">' + GEAR + '</button>' +
      '<div class="lang-menu" id="lang-menu">' + soundButton() + themeButton() + langButton() + '</div>';
    const more = lang.querySelector('.lang-more');
    const close = () => { lang.classList.remove('open'); more.setAttribute('aria-expanded', 'false'); };
    more.addEventListener('click', () => {
      const open = !lang.classList.contains('open');
      lang.classList.toggle('open', open);
      more.setAttribute('aria-expanded', String(open));
    });
    document.addEventListener('click', (ev) => { if (!lang.contains(ev.target)) close(); });
    lang.addEventListener('keydown', (ev) => { if (ev.key === 'Escape' && lang.classList.contains('open')) { close(); more.focus(); } });
    lang.querySelector('[data-lang]').addEventListener('click', (ev) => setLang(ev.currentTarget.dataset.lang));
    lang.querySelector('[data-sound-toggle]').addEventListener('click', toggleSound);
    lang.querySelector('[data-theme-toggle]').addEventListener('click', toggleTheme);
  }
}

const BELL = '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M18 8a6 6 0 10-12 0c0 7-3 9-3 9h18s-3-2-3-9"/><path d="M13.7 21a2 2 0 01-3.4 0"/></svg>';

// ------------------------------------------------------------------ notifications dans le site

/**
 * La cloche de l'en-tête : ce qui est nouveau pour le joueur, calculé à chaque page à partir de ce que le
 * navigateur sait déjà (Bug du jour, série, révisions, golf, saison) et, avec un compte, de sa place au
 * classement. Une notification lue ne revient pas ; le lendemain, celles du jour reviennent.
 */
let rankNotice = null; // { rang, devant } : demandé une fois par visite

// ------------------------------------------------------------------ installer l'app

/**
 * Le site s'installe comme une app (manifest.webmanifest) : plein écran, une icône, et sur iPhone c'est la
 * seule façon de recevoir les notifications. Android propose l'installation (beforeinstallprompt) ; sur
 * iPhone il faut passer par le bouton Partager de Safari.
 */
let installPrompt = null;
window.addEventListener('beforeinstallprompt', (ev) => {
  ev.preventDefault();
  installPrompt = ev;
});
window.addEventListener('appinstalled', () => {
  installPrompt = null;
  local.set('installed', true);
});
function isInstalled() {
  return matchMedia('(display-mode: standalone)').matches || navigator.standalone === true || local.get('installed', false) === true;
}
function isIos() {
  return /iPhone|iPad|iPod/.test(navigator.userAgent) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
}
/** Un téléphone ou une tablette, pas encore installé : c'est à eux qu'on le propose. */
function canInstall() {
  return S.mode === 'static' && !isInstalled() && matchMedia('(pointer: coarse)').matches;
}
function weekKey(d = new Date()) {
  return String(Math.floor((d.getTime() - Date.UTC(2026, 10, 30)) / (7 * 864e5)));
}
function pageInstall() {
  const ios = isIos();
  const done = isInstalled();
  const steps = ios ? ['install.ios1', 'install.ios2', 'install.ios3'] : ['install.android1', 'install.android2'];
  app.innerHTML = '<div class="container page install">' + pageHead(t('install.title'), esc(t('install.lead'))) +
    (done ? '<p class="well install-done">' + esc(t('install.done')) + '</p>'
      : '<section class="well install-box">' +
        (!ios ? '<p><button class="btn primary" type="button" data-install' + (installPrompt ? '' : ' hidden') + '>' + esc(t('install.button')) + '</button></p>' : '') +
        '<p class="install-how">' + esc(t(ios ? 'install.ios_how' : 'install.android_how')) + '</p>' +
        '<ol class="install-steps">' + steps.map((k) => '<li>' + esc(t(k)) + '</li>').join('') + '</ol></section>') +
    '<ul class="install-why"><li>' + esc(t('install.why1')) + '</li><li>' + esc(t('install.why2')) + '</li><li>' + esc(t('install.why3')) + '</li></ul></div>';
  const b = $('[data-install]', app);
  if (b) {
    b.addEventListener('click', async () => {
      if (!installPrompt) return;
      installPrompt.prompt();
      const { outcome } = await installPrompt.userChoice;
      installPrompt = null;
      if (outcome === 'accepted') { local.set('installed', true); pageInstall(); renderNotif(); }
    });
    // l'invitation d'Android peut arriver après l'affichage de la page
    if (!installPrompt) window.addEventListener('beforeinstallprompt', () => { if ($('[data-install]')) $('[data-install]').hidden = false; }, { once: true });
  }
}
function notifications() {
  const out = [];
  const today = dayKey(new Date());
  const bt = bugToday();
  const rec = bt ? bugRecord(bt.day) : null;
  if (bt && !(rec && rec.done)) out.push({ id: 'bug:' + today, href: '#/bug', text: t('notif.bug', { n: bt.n }) });
  const streak = S.stats ? S.stats.streak || 0 : 0;
  const played = S.mode !== 'static' || local.get('days', []).includes(today);
  if (streak > 0 && !played) out.push({ id: 'streak:' + today, href: '#/bug', text: t('notif.streak', { n: streak }) });
  const due = S.mode === 'static' ? dueReviews().length + errDue().length : 0;
  if (due) out.push({ id: 'review:' + today + ':' + due, href: '#/revision', text: t('notif.review', { n: due }) });
  const g = golfToday();
  if (g && !golfBest(g.week)) out.push({ id: 'golf:' + g.week, href: '#/golf', text: t('notif.golf', { n: g.week, title: g.defi.title }) });
  if (g && g.week > 1 && golfBest(g.week - 1)) out.push({ id: 'golfres:' + (g.week - 1), href: '#/golf', text: t('notif.golf_open', { n: g.week - 1 }) });
  if (accountEnabled() && new Date().getDate() <= 3) out.push({ id: 'season:' + today.slice(0, 7), href: '#/classement', text: t('notif.season') });
  if (canInstall()) out.push({ id: 'install:' + weekKey(), href: '#/installer', text: t(isIos() ? 'notif.install_ios' : 'notif.install') });
  const seen = local.get('rank_seen', 0);
  if (rankNotice && seen && rankNotice.rang > seen) {
    out.push({ id: 'rank:' + rankNotice.rang + ':' + (rankNotice.devant || ''), href: '#/classement',
      text: rankNotice.devant ? t('notif.rank_passed', { pseudo: rankNotice.devant, n: rankNotice.rang }) : t('notif.rank_down', { n: rankNotice.rang }) });
  }
  return out;
}
function notifRead() {
  const r = local.get('notif_read', []);
  return Array.isArray(r) ? r : [];
}
function renderNotif() {
  const box = $('#notif');
  if (!box) return;
  const list = notifications();
  const read = new Set(notifRead());
  const fresh = list.filter((n) => !read.has(n.id)).length;
  const open = box.classList.contains('open');
  box.innerHTML = '<button type="button" class="lang-btn notif-btn" aria-expanded="' + open + '" aria-controls="notif-panel" aria-label="' +
    esc(fresh ? t('notif.label_new', { n: fresh }) : t('notif.label')) + '" title="' + esc(t('notif.label')) + '">' + BELL +
    (fresh ? '<span class="notif-count" aria-hidden="true">' + fresh + '</span>' : '') + '</button>' +
    '<div class="notif-panel" id="notif-panel"><p class="notif-head">' + esc(t('notif.title')) + '</p>' +
    (list.length ? '<ul class="notif-list">' + list.map((n) => '<li' + (read.has(n.id) ? '' : ' class="new"') + '><a href="' + n.href + '">' + esc(n.text) + '</a></li>').join('') + '</ul>'
      : '<p class="notif-empty">' + esc(t('notif.empty')) + '</p>') +
    (accountEnabled() && 'PushManager' in window ? '<p class="notif-foot"><a href="#/profil/rappel">' + esc(t('notif.push_link')) + '</a></p>' : '') + '</div>';
  const btn = $('.notif-btn', box);
  btn.addEventListener('click', () => {
    const now = !box.classList.contains('open');
    box.classList.toggle('open', now);
    btn.setAttribute('aria-expanded', String(now));
    if (now) {
      // ouvert = lu : le compteur s'efface, les nouvelles restent marquées jusqu'à la fermeture
      local.set('notif_read', [...new Set([...notifRead(), ...list.map((n) => n.id)])].slice(-200));
      const c = $('.notif-count', btn);
      if (c) c.remove();
      btn.setAttribute('aria-label', t('notif.label'));
    } else renderNotif();
  });
  box.querySelectorAll('.notif-panel a').forEach((a) => a.addEventListener('click', () => box.classList.remove('open')));
  if (!box.dataset.bound) {
    box.dataset.bound = '1';
    document.addEventListener('click', (ev) => { if (box.classList.contains('open') && !box.contains(ev.target)) { box.classList.remove('open'); renderNotif(); } });
    box.addEventListener('keydown', (ev) => { if (ev.key === 'Escape' && box.classList.contains('open')) { box.classList.remove('open'); renderNotif(); $('.notif-btn', box).focus(); } });
  }
  if (rankNotice === null && accountEnabled()) {
    rankNotice = false;
    Account.ready.then(async () => {
      if (!Account.sb || !Account.user || !Account.ranking) return;
      const { data } = await Account.sb.rpc('my_rank');
      const me = Array.isArray(data) && data[0];
      if (me && Number.isFinite(Number(me.rang))) {
        rankNotice = { rang: Number(me.rang), devant: typeof me.devant === 'string' ? me.devant : '' };
        if (!box.classList.contains('open')) renderNotif();
      }
    }).catch(() => {});
  }
}

const GEAR = '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 00.3 1.8l.1.1a2 2 0 11-2.8 2.8l-.1-.1a1.7 1.7 0 00-1.8-.3 1.7 1.7 0 00-1 1.5V21a2 2 0 11-4 0v-.1a1.7 1.7 0 00-1.1-1.5 1.7 1.7 0 00-1.8.3l-.1.1a2 2 0 11-2.8-2.8l.1-.1a1.7 1.7 0 00.3-1.8 1.7 1.7 0 00-1.5-1H3a2 2 0 110-4h.1a1.7 1.7 0 001.5-1.1 1.7 1.7 0 00-.3-1.8l-.1-.1a2 2 0 112.8-2.8l.1.1a1.7 1.7 0 001.8.3H9a1.7 1.7 0 001-1.5V3a2 2 0 114 0v.1a1.7 1.7 0 001 1.5 1.7 1.7 0 001.8-.3l.1-.1a2 2 0 112.8 2.8l-.1.1a1.7 1.7 0 00-.3 1.8V9a1.7 1.7 0 001.5 1H21a2 2 0 110 4h-.1a1.7 1.7 0 00-1.5 1z"/></svg>';
const FLAME = '<svg class="chip-ic" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12.5 2c.6 3.4 4.9 5.6 4.9 11a5.4 5.4 0 01-10.8 0c0-2.4 1.1-4 2.3-5.1.1 2.2 1.1 3.4 2.3 3.4-.4-3.2-.1-6.3 1.3-9.3z"/></svg>';
const PERSON = '<svg class="chip-ic" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="8" r="4"/><path d="M4 21c0-4.4 3.6-7 8-7s8 2.6 8 7"/></svg>';

// ------------------------------------------------------------------ sons (synthétisés, façon borne d'arcade)

// Chaque son : des notes [fréquence Hz, départ s, durée s, forme, volume]. Aucun fichier audio : tout est
// généré par Web Audio, à faible volume. Coupables depuis l'en-tête (réglage gardé dans le navigateur).
const SOUNDS = {
  win: [[523, 0, 0.09], [659, 0.08, 0.09], [784, 0.16, 0.09], [1047, 0.24, 0.28]],
  ko: [[220, 0, 0.11], [165, 0.1, 0.24]],
  coin: [[988, 0, 0.06], [1319, 0.06, 0.2]],
  level: [[523, 0, 0.1], [523, 0.11, 0.1], [523, 0.22, 0.1], [698, 0.33, 0.16], [880, 0.5, 0.16], [1047, 0.68, 0.4]],
  badge: [[1568, 0, 0.07, 'triangle'], [2093, 0.07, 0.07, 'triangle'], [2637, 0.14, 0.22, 'triangle']],
  right: [[880, 0, 0.07], [1175, 0.07, 0.14]],
  wrong: [[196, 0, 0.18, 'sawtooth', 0.035]],
  go: [[440, 0, 0.1], [440, 0.3, 0.1], [880, 0.6, 0.28]],
  tap: [[660, 0, 0.05, 'triangle']],
  // game over : quatre notes qui descendent, puis une note grave qui traîne
  gameover: [[494, 0, 0.16], [466, 0.18, 0.16], [440, 0.36, 0.16], [415, 0.54, 0.16], [208, 0.74, 0.12], [196, 0.88, 0.6, 'triangle', 0.08]],
};
const Sfx = { ctx: null };
function soundOn() {
  return local.get('sound', true) !== false;
}
/** Joue un son ; `pitch` décale toutes les notes (en demi-tons), pour les étoiles qui montent. */
function sfx(name, delay = 0, pitch = 0) {
  const notes = SOUNDS[name];
  if (!notes || !soundOn()) return;
  try {
    const C = window.AudioContext || window.webkitAudioContext;
    if (!C) return;
    const c = Sfx.ctx || (Sfx.ctx = new C());
    if (c.state === 'suspended') c.resume();
    const t0 = c.currentTime + 0.01 + delay;
    const k = Math.pow(2, pitch / 12);
    for (const [f, start, dur, type = 'square', vol = 0.05] of notes) {
      const o = c.createOscillator();
      const g = c.createGain();
      o.type = type;
      o.frequency.setValueAtTime(f * k, t0 + start);
      g.gain.setValueAtTime(0.0001, t0 + start);
      g.gain.exponentialRampToValueAtTime(vol, t0 + start + 0.01);
      g.gain.exponentialRampToValueAtTime(0.0001, t0 + start + dur);
      o.connect(g).connect(c.destination);
      o.start(t0 + start);
      o.stop(t0 + start + dur + 0.03);
    }
  } catch (_) { /* pas de son, rien de grave */ }
}

const SPEAKER = '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M4 9v6h4l5 4V5L8 9H4z"/><path d="M16.5 8.5a5 5 0 010 7M19 6a8.5 8.5 0 010 12"/></svg>';
const MUTED = '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M4 9v6h4l5 4V5L8 9H4z"/><path d="M17 9l5 6M22 9l-5 6"/></svg>';

/** Le bouton montre l'état actuel (haut-parleur ou barré) et dit ce qu'il fait. */
function soundButton() {
  const on = soundOn();
  const label = t(on ? 'site.sound_off' : 'site.sound_on');
  return '<button type="button" class="lang-btn theme-btn" data-sound-toggle aria-pressed="' + on + '" aria-label="' + esc(label) + '" title="' + esc(label) + '">' + (on ? SPEAKER : MUTED) + '</button>';
}
function toggleSound(ev) {
  local.set('sound', !soundOn());
  ev.currentTarget.outerHTML = soundButton();
  const nb = $('#lang [data-sound-toggle]');
  nb.addEventListener('click', toggleSound);
  nb.focus();
  sfx('tap');
}

// Thème clair ou sombre : le choix enregistré (appliqué dès index.html), sinon celui du système.
const SUN = '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M2 12h2M20 12h2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></svg>';
const MOON = '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M20 14.5A8 8 0 019.5 4 8 8 0 1020 14.5z"/></svg>';

function currentTheme() {
  const set = document.documentElement.dataset.theme;
  if (set === 'light' || set === 'dark') return set;
  return matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
}

/** Le bouton propose l'autre thème : un soleil en sombre, une lune en clair. */
function themeButton() {
  const next = currentTheme() === 'dark' ? 'light' : 'dark';
  const label = t(next === 'light' ? 'site.theme_light' : 'site.theme_dark');
  return '<button type="button" class="lang-btn theme-btn" data-theme-toggle aria-label="' + esc(label) + '" title="' + esc(label) + '">' + (next === 'light' ? SUN : MOON) + '</button>';
}

function toggleTheme(ev) {
  const next = currentTheme() === 'dark' ? 'light' : 'dark';
  document.documentElement.dataset.theme = next;
  local.set('theme', next);
  const meta = document.querySelector('meta[name="theme-color"]');
  if (meta) meta.content = next === 'light' ? '#f8f6f1' : '#16131b';
  const b = ev.currentTarget;
  b.outerHTML = themeButton();
  const nb = $('#lang [data-theme-toggle]');
  nb.addEventListener('click', toggleTheme);
  nb.focus();
}

function renderFooter() {
  $('#foot').innerHTML = '<div class="container">' +
    '<p class="mast" aria-hidden="true">Rouille<b>Academy</b></p>' +
    '<nav class="foot-links" aria-label="' + esc(t('site.foot_nav')) + '">' +
    // le menu et la langue sont déjà dans l'en-tête : ici, seulement ce qui n'est nulle part ailleurs
    '<a href="' + REPO + '" rel="noopener">' + esc(t('site.foot_repo')) + '</a>' +
    '<a href="#/confidentialite">' + esc(t('site.foot_privacy')) + '</a></nav>' +
    '<p class="legal">' + esc(t('site.foot_legal')) + '</p></div>';
}

/**
 * Même chapitre, autre exercice (« Niveau suivant », lien de la carte) : on ne redessine pas la page,
 * on ouvre l'exercice et on y glisse depuis l'endroit où l'on est.
 */
function stayInChapter() {
  const [page, id, focus] = (location.hash || '#/').slice(2).split('/');
  if (page !== 'c' || !id || !focus || app.dataset.chapter !== id || !$('.ex, .quiz', app)) return false;
  renderHeader();
  focusChapter(focus, false);
  return true;
}

function focusChapter(focus, instant) {
  let target = null;
  if (focus === 'quiz') target = $('.quiz', app);
  else if (focus) {
    target = $('.ex[data-ex="' + CSS.escape(focus) + '"]', app);
    if (target && !target.classList.contains('current')) {
      // l'exercice qu'on vient de finir se replie, le suivant s'ouvre
      for (const old of app.querySelectorAll('.ex.current')) {
        old.classList.remove('current');
        if (old.classList.contains('open')) $('.ex-head', old).click();
      }
      target.classList.add('current');
    }
    if (target && !target.classList.contains('open')) $('.ex-head', target).click();
    // Cours, puis exercice : le premier exercice d'un arrêt se lit à partir de la partie de leçon qui le précède
    // (le tout premier, depuis le début du chapitre).
    const stop = target && target.closest('.ex-stop');
    if (stop && $('.ex', stop) === target) {
      let part = stop.previousElementSibling;
      while (part && part.tagName !== 'H2') part = part.previousElementSibling;
      const parts = [...$('#lesson', app).querySelectorAll('h2')];
      target = part && parts.indexOf(part) > 0 ? part : $('#lesson h1', app) || part || target;
    }
  }
  if (target) target.scrollIntoView({ block: 'start', behavior: instant || reduceMotion() ? 'auto' : 'smooth' });
}

function route() {
  const parts = (location.hash || '#/').slice(2).split('/');
  renderHeader();
  window.scrollTo(0, 0);
  delete app.dataset.chapter;
  stopTimers();
  const [page, arg] = parts;
  if (page === 'c' && arg) return pageChapter(arg, parts[2]);
  if (page === 'parcours') return pagePath();
  if (page === 'bug') return pageBug();
  if (page === 'revision') return pageReview();
  if (page === 'golf') return pageGolf();
  if (page === 'boss' && arg) return pageBoss(arg);
  if (page === 'defis') return pageDefis();
  if (page === 'communaute') return pageCommunity(arg);
  if (page === 'defi' && arg) return pageDefi(arg, parts[2], parts[3]);
  if (page === 'playground') return pagePlayground();
  if (page === 'erreurs') return pageErrors();
  if (page === 'profil') return pageProfile(arg);
  if (page === 'installer') return pageInstall();
  if (page === 'classement') return pageRanking();
  if (page === 'fin') return pageEnd();
  if (page === 'confidentialite') return pageLegal();
  if (page === 'admin') return pageAdmin();
  if (page === 'duel') return pageDuel(arg);
  return pageHome();
}

let timers = [];
function stopTimers() {
  timers.forEach(clearInterval);
  timers = [];
}

// Continuer dans VS Code (version en ligne) : récupérer le projet, installer l'extension, ouvrir un exercice.
const EXT_URI = 'vscode://rouille-academy.rouille-academy';

function vscodeBar() {
  if (S.mode !== 'static') return '';
  return '<div class="vs-bar"><button class="btn small" type="button" data-vscode>' + esc(t('site.vs_continue')) + '</button></div>';
}

function openVscodeHelp() {
  let dlg = $('#vscode-help');
  if (!dlg) {
    const clone = 'vscode://vscode.git/clone?url=' + encodeURIComponent(REPO + '.git');
    dlg = h('<dialog class="login vs-help" id="vscode-help" aria-labelledby="vs-h"><form method="dialog">' +
      '<h2 id="vs-h">' + esc(t('site.vs_title')) + '</h2><p class="lead">' + esc(t('site.vs_line')) + '</p>' +
      '<ol class="vs-steps">' +
      '<li><b>' + esc(t('site.vs_step_rust')) + '</b><p>' + esc(t('site.vs_step_rust_line')) + '</p>' +
      '<span class="vs-btns"><a class="btn small" href="https://rustup.rs/" target="_blank" rel="noopener">' + esc(t('site.vs_rust_btn')) + '</a>' +
      '<a class="btn small" href="https://git-scm.com/downloads" target="_blank" rel="noopener">' + esc(t('site.vs_git_btn')) + '</a></span></li>' +
      '<li><b>' + esc(t('site.vs_step_clone')) + '</b><p>' + esc(t('site.vs_step_clone_line')) + '</p>' +
      '<a class="btn small primary" href="' + esc(clone) + '">' + esc(t('site.vs_clone_btn')) + '</a></li>' +
      '<li><b>' + esc(t('site.vs_step_ext')) + '</b><p>' + esc(t('site.vs_step_ext_line')) + '</p>' +
      '<a class="btn small" href="rouille-academy.vsix" download>' + esc(t('site.vs_ext_btn')) + '</a>' +
      '<p class="note">' + t('site.vs_step_ext_cli') + '</p></li>' +
      '</ol><p class="note">' + esc(t('site.vs_after')) + '</p>' +
      '<button class="btn small login-close" value="">' + esc(t('site.login_close')) + '</button></form></dialog>');
    document.body.appendChild(dlg);
  }
  dlg.showModal();
}

function staticBanner() {
  return S.mode === 'static' ? '<p class="well banner">' + t('site.static_banner') + '</p>' : '';
}

// ------------------------------------------------------------------ blocs partagés

function lessons() {
  return S.course.chapters.filter((c) => c.kind !== 'project');
}
function projects() {
  return S.course.chapters.filter((c) => c.kind === 'project' && c.season !== 2);
}
function season2() {
  return S.course.chapters.filter((c) => c.season === 2);
}
function nextExercise() {
  const all = courseExercises();
  if (S.stats && S.stats.next) return all.find((e) => e.id === S.stats.next);
  return all.find((e) => e.kind !== 'step' && !isDone(e.id));
}

/** Le chapitre dont tous les exercices sont faits mais pas le quiz, s'il vient avant le prochain exercice. */
function pendingQuiz() {
  const nx = nextExercise();
  for (const ch of S.course.chapters) {
    if (nx && (ch.exercises || []).some((x) => x.id === nx.id)) return null;
    if ((ch.quiz || []).length && !quizStars(ch) && (ch.exercises || []).every((x) => isDone(x.id))) return ch;
  }
  return null;
}

/** Nombre de défis du cours réussis au moins une fois. */
function defisWon(s) {
  const won = (s && s.progress && s.progress.defis) || {};
  return (S.course.defis || []).filter((d) => won[d.id] !== undefined).length;
}

/** La ligne de score : la progression du joueur, sinon ce que contient le cours. */
function scoreHtml(s = S.stats) {
  const fig = (n, key) => '<div><span class="figure">' + n + '</span><small>' + esc(t(key)) + '</small></div>';
  if (!s) {
    const exs = allExercises().filter((e) => e.kind !== 'step').length;
    return '<div class="score">' + fig(lessons().length, 'site.fig.chapters') + fig(exs, 'site.fig.exercises') +
      fig((S.course.defis || []).length, 'site.fig.defis') + fig(projects().length, 'site.fig.projects') + '</div>';
  }
  const span = (s.next_xp || s.xp) - s.level_xp;
  const pct = s.next_xp ? Math.min(100, Math.round(((s.xp - s.level_xp) / Math.max(1, span)) * 100)) : 100;
  return '<div class="score-head"><h2>' + esc(t('site.score_title', { n: s.level, title: s.level_title })) + '</h2>' +
    '<span class="muted">' + s.xp + (s.next_xp ? ' / ' + s.next_xp : '') + ' XP</span></div>' +
    '<div class="levelbar" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="' + pct + '"><i style="transform:scaleX(' + pct / 100 + ')"></i></div>' +
    '<div class="score">' + fig(s.xp, 'site.fig.xp') + fig(s.done + '/' + s.total, 'site.fig.done') + fig(defisWon(s) + '/' + (S.course.defis || []).length, 'site.fig.defis_done') + fig(s.streak, 'site.fig.streak') + '</div>';
}

// ------------------------------------------------------------------ jeu : carte du parcours, étoiles, victoire
//
// Chaque exercice est un niveau sur un chemin qui serpente. On gagne 3 étoiles sans indice, 2 avec.
// Le quiz du chapitre est le dernier niveau de la zone (étoiles selon le score).

const reduceMotion = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

function doneMap() {
  if (S.mode === 'static') return local.get('done', {});
  return (S.stats && S.stats.progress && S.stats.progress.done) || {};
}

/** Étoiles d'un exercice : 0 (pas fait), 2 (réussi avec un indice), 3 (réussi sans aide). */
function starsFor(e) {
  const v = doneMap()[e.id];
  if (v === undefined || v === null || v === false) return 0;
  const xp = typeof v === 'number' ? v : (v && v.xp) || 0;
  return xp >= (e.difficulty || 1) * 10 ? 3 : 2;
}

/** Étoiles du quiz d'un chapitre, selon le meilleur score. */
function quizStars(ch) {
  const total = (ch.quiz || []).length;
  if (!total) return 0;
  const q = S.mode === 'static' ? local.get('quiz', {})[ch.id] : ((S.stats && S.stats.progress && S.stats.progress.quiz) || {})[ch.id];
  const best = typeof q === 'number' ? q : (q && q.best) || 0;
  if (!best) return 0;
  return best >= total ? 3 : best / total >= 0.6 ? 2 : 1;
}

function starsHtml(n, cls) {
  let s = '';
  for (let i = 0; i < 3; i++) s += '<i class="' + (i < n ? 'on' : '') + '" style="--i:' + i + '"></i>';
  return '<span class="stars ' + (cls || '') + '" role="img" aria-label="' + esc(t('site.stars_label', { n })) + '">' + s + '</span>';
}

// Positions des niveaux sur le chemin (en % de la largeur), répétées de zone en zone.
const TRAIL_X = [50, 63, 70, 63, 50, 37, 30, 37];
const TRAIL_ROW = 120;

function zoneLevels(ch) {
  const out = (ch.exercises || []).map((e) => ({ kind: 'ex', e, id: e.id, title: e.title || e.id, stars: starsFor(Object.assign({ chapter: ch.id }, e)) }));
  if ((ch.quiz || []).length) out.push({ kind: 'quiz', id: 'quiz', title: t('site.map_quiz'), stars: quizStars(ch) });
  return out;
}

function trailPath(points, upto) {
  let d = '';
  for (let i = 0; i <= upto && i < points.length; i++) {
    const [x, y] = points[i];
    if (i === 0) d += 'M' + x + ' ' + y;
    else {
      const [px, py] = points[i - 1];
      d += ' C' + px + ' ' + (py + TRAIL_ROW / 2) + ' ' + x + ' ' + (y - TRAIL_ROW / 2) + ' ' + x + ' ' + y;
    }
  }
  return d;
}

function zoneHtml(ch, idx, nx, offset, open, pq) {
  const levels = zoneLevels(ch);
  const doneCount = levels.filter((l) => l.stars > 0).length;
  const got = levels.reduce((s, l) => s + l.stars, 0);
  const max = levels.length * 3;
  const complete = levels.length && levels.every((l) => l.stars > 0);
  const project = ch.kind === 'project';
  const points = levels.map((_, i) => [TRAIL_X[(i + offset) % TRAIL_X.length], i * TRAIL_ROW + TRAIL_ROW / 2]);
  let lastDone = -1;
  levels.forEach((l, i) => { if (l.stars > 0) lastDone = i; });
  const height = levels.length * TRAIL_ROW;
  // Ferris s'installe dans le vide laissé par le virage le plus marqué du chemin.
  let decor = '';
  if (levels.length >= 3) {
    let far = 1;
    for (let i = 1; i < levels.length - 1; i++) if (Math.abs(points[i][0] - 50) > Math.abs(points[far][0] - 50)) far = i;
    const dx = points[far][0] < 50 ? 80 : 20;
    decor = '<span class="trail-decor' + (complete ? ' won' : '') + '" style="--x:' + dx + '%;--y:' + points[far][1] + 'px" aria-hidden="true">' + CRAB + starsHtml(complete ? 3 : 0, 'decor-stars') + '</span>';
  }
  const nodes = levels.map((l, i) => {
    const current = pq ? l.kind === 'quiz' && pq.id === ch.id : nx && l.kind === 'ex' && nx.id === l.id;
    const state = l.stars ? 'done' : current ? 'current' : 'todo';
    const href = '#/c/' + ch.id + '/' + l.id;
    const label = t('site.node_label', { title: l.title, state: (state === 'done' ? t('site.node_done') : state === 'current' ? t('site.node_current') : t('site.node_todo')) });
    return '<li><a class="node ' + state + (l.kind === 'quiz' ? ' quiz' : '') + (project ? ' step' : '') + '" href="' + esc(href) + '" style="--x:' + points[i][0] + '%;--y:' + points[i][1] + 'px;--n:' + i + '" aria-label="' + esc(label) + '"' +
      ' data-title="' + esc(l.title) + '" data-state="' + state + '" data-kind="' + l.kind + '"' + (current ? ' aria-current="step" id="here"' : '') + '>' +
      (current ? '<span class="node-bubble" aria-hidden="true">' + esc(t('site.pop_start')) + '</span>' : '') +
      '<span class="node-disc" aria-hidden="true">' + (l.kind === 'quiz' ? '<b>?</b>' : i + 1) + '</span>' +
      ((l.kind === 'ex' && !project) || l.kind === 'quiz' ? starsHtml(l.stars, 'node-stars') : '') + '</a></li>';
  }).join('');
  const pct = levels.length ? doneCount / levels.length : 0;
  // Une zone repliée tient sur une ligne : titre, progression, étoiles. Seule la zone en cours est ouverte.
  return '<details class="zone' + (complete ? ' complete' : '') + (project ? ' project' : '') + '" id="zone-' + esc(ch.id) + '"' + (open ? ' open' : '') + '>' +
    '<summary class="zone-head"><span class="zone-num" aria-hidden="true">' + pad2(idx + 1) + '</span>' +
    '<span class="zone-t"><h2 class="zone-title" id="zh-' + esc(ch.id) + '">' + esc(ch.title) + '</h2>' +
    '<span class="zone-sum">' + esc(ch.summary || '') + '</span>' +
    (levels.length ? '<span class="zone-bar" aria-hidden="true"><i style="transform:scaleX(' + pct + ')"></i></span>' : '') + '</span>' +
    '<span class="zone-meta">' + (complete ? '<span class="zone-stamp">' + esc(t('site.zone_done')) + '</span>' : '') +
    (levels.length ? '<span class="zone-count">' + esc(t('site.zone_levels', { n: doneCount, total: levels.length })) + '</span>' : '') +
    (project ? '' : '<span class="zone-stars">' + starsHtml(1, 'mini') + esc(t('site.zone_stars', { n: got, total: max })) + '</span>') +
    '<svg class="zone-chev" viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="3" aria-hidden="true"><path d="M6 9l6 6 6-6"/></svg></span></summary>' +
    '<div class="zone-body">' +
    (levels.length ? '<div class="trail" style="--h:' + height + 'px">' +
      '<svg class="trail-line" viewBox="0 0 100 ' + height + '" preserveAspectRatio="none" aria-hidden="true">' +
      '<path class="todo" d="' + trailPath(points, levels.length - 1) + '"/>' +
      (lastDone > 0 ? '<path class="done" d="' + trailPath(points, lastDone) + '"/>' : '') + '</svg>' +
      decor + '<ol class="trail-nodes">' + nodes + '</ol></div>' : '') +
    '</div></details>';
}

/** Ouvre la fiche d'un niveau sous son nœud : titre, étoiles et bouton pour y aller. */
function nodePop(node) {
  const open = $('.node-pop');
  const same = open && open.previousElementSibling === node;
  if (open) {
    open.previousElementSibling.setAttribute('aria-expanded', 'false');
    open.remove();
  }
  if (same) return;
  const st = node.dataset.state;
  const go = node.dataset.kind === 'quiz' ? t('site.pop_quiz') : st === 'done' ? t('site.pop_redo') : t('site.pop_start');
  const pop = h('<div class="node-pop' + (st === 'todo' ? '' : ' ' + st) + '" role="dialog" aria-label="' + esc(node.dataset.title) + '" style="' + esc(node.getAttribute('style')) + '">' +
    '<p class="node-pop-t">' + esc(node.dataset.title) + '</p>' +
    '<p class="node-pop-s">' + esc(st === 'done' ? t('site.node_done') : st === 'current' ? t('site.node_current') : t('site.node_todo')) + '</p>' +
    '<a class="btn small ' + (st === 'todo' ? '' : 'primary') + '" href="' + esc(node.getAttribute('href')) + '">' + esc(go) + '</a></div>');
  node.after(pop);
  node.setAttribute('aria-expanded', 'true');
  $('a', pop).focus({ preventScroll: true });
}

document.addEventListener('click', (e) => {
  const node = e.target.closest('.map .node');
  if (node && !e.ctrlKey && !e.metaKey && !e.shiftKey) {
    e.preventDefault();
    nodePop(node);
  } else if (!e.target.closest('.node-pop') && $('.node-pop')) nodePop($('.node-pop').previousElementSibling);
});
document.addEventListener('keydown', (e) => {
  const pop = $('.node-pop');
  if (e.key === 'Escape' && pop) {
    const node = pop.previousElementSibling;
    nodePop(node);
    node.focus();
  }
});

/**
 * La carte du parcours. Avec `around` (l'accueil), seulement trois zones : celle en cours, la précédente
 * et la suivante (1-2-3 au début, les trois dernières à la fin), toutes repliées.
 */
function pathMap(list, around) {
  const nx = nextExercise();
  let offset = 0;
  // Seule la zone du prochain niveau est ouverte : les autres tiennent sur une ligne.
  const pq = pendingQuiz();
  const here = pq || (nx ? list.find((ch) => (ch.exercises || []).some((e) => e.id === nx.id)) : null);
  const openId = here && !around ? here.id : '';
  let from = 0;
  let to = list.length;
  if (around) {
    const cur = here ? list.indexOf(here) : nx ? 0 : list.length - 1;
    from = Math.max(0, Math.min(Math.max(cur, 0) - 1, list.length - 3));
    to = Math.min(list.length, from + 3);
  }
  return '<div class="map">' + list.map((ch, i) => {
    const html = i >= from && i < to ? zoneHtml(ch, i, nx, offset, ch.id === openId, pq) : '';
    offset += zoneLevels(ch).length;
    return html;
  }).join('') + '</div>';
}

/** Amène la carte sur le niveau en cours. */
function scrollToHere() {
  const here = $('#here');
  if (!here) return;
  requestAnimationFrame(() => here.scrollIntoView({ block: 'center', behavior: reduceMotion() ? 'auto' : 'smooth' }));
}

/** Compte de 0 à n (ou affiche n directement si les animations sont réduites). */
function countUp(el, from, to, ms) {
  if (reduceMotion() || to === from) { el.textContent = to; return; }
  const t0 = performance.now();
  const step = (now) => {
    const k = Math.min(1, (now - t0) / ms);
    el.textContent = Math.round(from + (to - from) * (1 - Math.pow(1 - k, 3)));
    if (k < 1) requestAnimationFrame(step);
  };
  requestAnimationFrame(step);
}

function levelPct(s, xp) {
  if (!s || !s.next_xp) return 100;
  return Math.max(0, Math.min(100, Math.round(((xp - s.level_xp) / Math.max(1, s.next_xp - s.level_xp)) * 100)));
}

/** Écran de victoire après un exercice réussi pour la première fois. */
function victory(e, r) {
  if (!r || !r.xp_gained) return;
  const s = r.stats || S.stats;
  const stars = starsFor(e);
  // la suite reste dans la même saison : la fin du cours mène à la page de fin, pas à la Saison 2
  const s2 = season2().some((c) => (c.exercises || []).some((x) => x.id === e.id));
  const all = s2 ? allExercises().filter((x) => isSeason2(x.chapter)) : courseExercises();
  const at = all.findIndex((x) => x.id === e.id);
  const next = all.slice(at + 1).find((x) => !isDone(x.id)) || all.find((x) => !isDone(x.id));
  const home = S.course.chapters.find((c) => (c.exercises || []).some((x) => x.id === e.id));
  const quizNext = home && (home.quiz || []).length && !quizStars(home) && (home.exercises || []).every((x) => isDone(x.id)) ? home : null;
  const before = Math.max(0, (s ? s.xp : 0) - r.xp_gained);
  // Une seule fois, après quelques réussites sans compte : proposer d'en créer un (jamais obligatoire).
  const nudge = S.mode === 'static' && accountEnabled() && Account.sb && !Account.user && !local.get('nudge', false) &&
    all.filter((x) => isDone(x.id)).length >= 3;
  if (nudge) local.set('nudge', true);
  let dlg = $('#victory');
  if (dlg) dlg.remove();
  dlg = h('<dialog class="login victory' + (r.level_up ? ' levelup' : '') + '" id="victory" aria-labelledby="v-h"><form method="dialog">' +
    '<p class="v-kicker" aria-hidden="true">' + CRAB + '</p>' +
    '<h2 id="v-h">' + esc(r.level_up && s ? t('site.v_levelup', { n: s.level }) : t('site.v_title')) + '</h2>' +
    (r.level_up && s ? '<p class="v-rank">' + esc(s.level_title) + '</p>' : '<p class="v-rank">' + esc(e.title || e.id) + '</p>') +
    starsHtml(stars, 'v-stars') +
    '<p class="v-xp">+<b>0</b> XP</p>' +
    (s ? '<div class="v-bar"><div class="levelbar" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="' + levelPct(s, s.xp) + '"><i style="transform:scaleX(' + (r.level_up ? 0 : levelPct(s, before)) / 100 + ')"></i></div>' +
      '<small class="muted">' + esc(s.next_xp ? t('site.v_to_next', { n: s.next_xp - s.xp, level: s.level + 1 }) : t('site.v_max')) + '</small></div>' : '') +
    (stars < 3 ? '<p class="note">' + esc(t('site.v_hint_star')) + '</p>' : '') +
    (nudge ? '<div class="v-nudge"><p>' + esc(t('site.v_nudge')) + '</p><button class="btn small" value="" data-login>' + esc(t('site.v_nudge_btn')) + '</button></div>' : '') +
    '<div class="login-actions">' +
    (quizNext ? '<a class="btn primary" href="#/c/' + esc(quizNext.id) + '/quiz" data-v-go>' + esc(t('site.v_quiz')) + '</a>' : '') +
    (next && !quizNext ? '<a class="btn primary" href="#/c/' + esc(next.chapter) + '/' + esc(next.id) + '" data-v-go>' + esc(t('site.v_next')) + '</a>' : '') +
    (!next && !quizNext && pathComplete() ? '<a class="btn primary" href="#/fin" data-v-go>' + esc(t('site.fin_go')) + '</a>' : '') +
    '<a class="btn" href="#/parcours" data-v-go>' + esc(t('site.v_map')) + '</a>' +
    '<button class="btn small" value="">' + esc(t('site.v_stay')) + '</button></div></form></dialog>');
  document.body.appendChild(dlg);
  dlg.querySelectorAll('[data-v-go]').forEach((a) => a.addEventListener('click', () => dlg.close()));
  dlg.addEventListener('close', () => setTimeout(() => dlg.remove(), 50));
  dlg.showModal();
  countUp($('.v-xp b', dlg), 0, r.xp_gained, 900);
  for (let i = 0; i < stars; i++) sfx('tap', 0.35 + i * 0.16, i * 4);
  sfx('coin', 0.4 + stars * 0.16);
  if (r.level_up) sfx('level', 0.9 + stars * 0.16);
  const bar = $('.v-bar i', dlg);
  if (bar && s) setTimeout(() => { bar.style.transform = 'scaleX(' + levelPct(s, s.xp) / 100 + ')'; }, reduceMotion() ? 0 : 450);
  if (r.level_up) confetti();
}

// ------------------------------------------------------------------ fin du parcours

const BOOK_URL = 'https://doc.rust-lang.org/book/';
const RBE_URL = 'https://doc.rust-lang.org/rust-by-example/';

/** Tous les niveaux du parcours (exercices et étapes de projet) sont réussis. */
function pathComplete() {
  const all = courseExercises();
  return all.length > 0 && all.every((e) => isDone(e.id));
}

/** Les chiffres de fin de parcours, tous tirés de la progression du joueur. */
function endFigures(s) {
  const all = courseExercises();
  const stars = all.reduce((n, e) => n + starsFor(e), 0);
  const badges = (s.badges || []);
  const days = S.mode === 'static' ? local.get('days', []) : ((s.progress && s.progress.days) || []);
  return {
    done: all.filter((e) => isDone(e.id)).length, total: all.length,
    stars, starsMax: all.length * 3,
    badges: badges.filter((b) => b.unlocked).length, badgesMax: badges.length,
    defis: defisWon(s), defisMax: (S.course.defis || []).length,
    days: new Set(days).size,
  };
}

function pageEnd() {
  const s = S.stats || (S.mode === 'static' ? staticStats(true) : null);
  if (!s) return pageHome();
  if (!pathComplete()) {
    const left = courseExercises().filter((e) => !isDone(e.id)).length;
    const nx = nextExercise() || courseExercises().find((e) => !isDone(e.id));
    app.innerHTML = '<div class="container page">' + pageHead(t('site.fin_todo_title'), esc(t('site.fin_todo', { n: left }))) +
      (nx ? '<a class="btn primary" href="#/c/' + esc(nx.chapter) + '/' + esc(nx.id) + '">' + esc(t('site.fin_continue')) + '</a>' : '') + '</div>';
    return;
  }
  const f = endFigures(s);
  const name = Account.user ? accountName(Account.user) : '';
  const fig = (n, max, key) => '<div><span class="figure">' + n + (max ? '<small>/' + max + '</small>' : '') + '</span><small>' + esc(t(key)) + '</small></div>';
  app.innerHTML = '<div class="container page end">' +
    '<div class="page-head"><p class="end-crab" aria-hidden="true">' + CRAB + '</p><h1 class="h-page">' + esc(t('site.fin_title')) + '</h1>' +
    '<p class="lead">' + esc(t('site.fin_lead', { chapters: lessons().length, projects: projects().length })) + '</p></div>' +
    '<section class="well end-card" aria-labelledby="end-card-h">' +
    '<h2 id="end-card-h">Rouille<b>Academy</b></h2>' +
    '<p class="end-who">' + esc(name ? t('site.fin_who', { name }) : t('site.fin_you')) + '</p>' +
    '<p class="end-rank">' + esc(t('site.score_title', { n: s.level, title: s.level_title })) + ' <span class="muted">' + s.xp + ' XP</span></p>' +
    '<div class="score end-score">' + fig(f.done, f.total, 'site.fig.done') + fig(f.stars, f.starsMax, 'site.fig.stars') +
    fig(f.badges, f.badgesMax, 'site.fig.badges') + fig(f.defis, f.defisMax, 'site.fig.defis_done') + fig(f.days, 0, 'site.fig.days') + '</div>' +
    '<div class="end-diploma"><label class="field"><span>' + esc(t('site.diploma_name')) + '</span>' +
    '<input id="diploma-name" maxlength="40" autocomplete="name" spellcheck="false" value="' + esc(name) + '"></label>' +
    '<div class="end-actions"><button class="btn primary" type="button" data-diploma>' + esc(t('site.diploma_btn')) + '</button>' +
    '<button class="btn" type="button" data-share>' + esc(t('site.fin_share')) + '</button></div></div></section>' +
    '<section class="end-next" aria-labelledby="end-next-h"><h2 id="end-next-h">' + esc(t('site.fin_next_title')) + '</h2><ul>' +
    (season2().length ? '<li><a href="#/parcours">' + esc(t('s2.fin_next')) + '</a></li>' : '') +
    '<li><a href="#/defis">' + esc(t('site.fin_next_defis')) + '</a></li>' +
    '<li><a href="#/communaute">' + esc(t('comm.fin_next')) + '</a></li>' +
    '<li><a href="' + BOOK_URL + '" rel="noopener">' + esc(t('site.fin_next_book')) + '</a></li>' +
    '<li><a href="' + RBE_URL + '" rel="noopener">' + esc(t('site.fin_next_rbe')) + '</a></li></ul></section></div>';
  $('[data-share]', app).addEventListener('click', () => shareEnd(s, f));
  $('[data-diploma]', app).addEventListener('click', (ev) => downloadDiploma(ev.currentTarget, s, f));
  if (!local.get('end_seen', false)) {
    local.set('end_seen', true);
    confetti();
  }
}

// ------------------------------------------------------------------ diplôme (PDF)

/**
 * Le diplôme est dessiné sur un canvas (A4 paysage), puis glissé tel quel dans un PDF d'une page écrit à la main :
 * aucune bibliothèque, rien n'est envoyé nulle part. Couleurs : les jetons --diploma-* (le diplôme garde son papier
 * clair, quel que soit le thème du site).
 */
async function downloadDiploma(btn, s, f) {
  const input = $('#diploma-name');
  const name = input.value.replace(/\s+/g, ' ').trim().slice(0, 40);
  if (!name) { input.focus(); toast(esc(t('site.diploma_need_name'))); return; }
  const label = btn.textContent;
  btn.disabled = true;
  btn.textContent = t('site.diploma_wip');
  try {
    const canvas = await drawDiploma(name, s, f);
    const blob = await new Promise((ok) => canvas.toBlob(ok, 'image/jpeg', 0.92));
    const pdf = jpegPdf(new Uint8Array(await blob.arrayBuffer()), canvas.width, canvas.height);
    const a = document.createElement('a');
    a.href = URL.createObjectURL(pdf);
    a.download = t('site.diploma_file') + '.pdf';
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(a.href), 10000);
    sfx('level');
  } catch (_) {
    toast(esc(t('site.diploma_fail')));
  } finally {
    btn.disabled = false;
    btn.textContent = label;
  }
}

/**
 * Carte postale (1200 × 630, le format des aperçus de liens) : papier du diplôme, bande turquoise, Ferris,
 * un grand titre et une ligne. Partagée comme image quand le téléphone sait le faire, sinon téléchargée.
 */
async function drawPostcard(kicker, title, line) {
  const W = 1200, H = 630;
  const css = getComputedStyle(document.documentElement);
  const tok = (n) => css.getPropertyValue(n).trim();
  const C = { paper: tok('--diploma-paper'), ink: tok('--diploma-ink'), muted: tok('--diploma-muted'), teal: tok('--diploma-teal'), gold: tok('--diploma-gold'), red: tok('--diploma-red') };
  const F = { display: tok('--font-display'), body: tok('--font-body'), pixel: tok('--font-outlier') };
  await Promise.all(['400 80px ' + F.display, '700 30px ' + F.body, '700 28px ' + F.pixel].map((x) => document.fonts.load(x).catch(() => {})));
  const cv = document.createElement('canvas');
  cv.width = W;
  cv.height = H;
  const g = cv.getContext('2d');
  g.fillStyle = C.paper;
  g.fillRect(0, 0, W, H);
  g.fillStyle = C.ink;
  g.globalAlpha = 0.05;
  for (let y = 40; y < H - 30; y += 24) for (let x = 40; x < W - 30; x += 24) g.fillRect(x, y, 3, 3);
  g.globalAlpha = 1;
  // bande turquoise à gauche, timbre doré à droite
  g.fillStyle = C.teal;
  g.fillRect(0, 0, 28, H);
  g.strokeStyle = C.gold;
  g.lineWidth = 6;
  g.setLineDash([10, 8]);
  g.strokeRect(W - 230, 40, 180, 180);
  g.setLineDash([]);
  const crab = new Image();
  crab.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(CRAB.replace('<svg ', '<svg xmlns="http://www.w3.org/2000/svg" ').replace('fill="currentColor"', 'fill="' + C.red + '" width="200" height="200"'));
  await crab.decode().catch(() => {});
  if (crab.complete && crab.naturalWidth) g.drawImage(crab, W - 210, 60, 140, 140);
  const fit = (txt, max, size, family, weight = '400') => {
    while (size > 28) { g.font = weight + ' ' + size + 'px ' + family; if (g.measureText(txt).width <= max) break; size -= 3; }
    return weight + ' ' + size + 'px ' + family;
  };
  g.textAlign = 'left';
  g.font = '700 28px ' + F.pixel;
  g.fillStyle = C.teal;
  g.fillText(kicker.toUpperCase(), 90, 120);
  const big = title.toUpperCase();
  g.font = fit(big, W - 380, 96, F.display);
  g.fillStyle = C.red;
  g.fillText(big, 94, 284);
  g.fillStyle = C.ink;
  g.fillText(big, 90, 280);
  // la ligne, sur deux lignes au plus
  g.font = '700 32px ' + F.body;
  g.fillStyle = C.ink;
  const words = String(line).split(' ');
  const rows = [''];
  for (const w of words) {
    const tryRow = (rows[rows.length - 1] + ' ' + w).trim();
    if (g.measureText(tryRow).width > W - 200 && rows[rows.length - 1]) rows.push(w);
    else rows[rows.length - 1] = tryRow;
  }
  rows.slice(0, 2).forEach((r, i) => g.fillText(r, 90, 380 + i * 46));
  g.font = '400 34px ' + F.display;
  const w1 = g.measureText('ROUILLE').width;
  g.fillStyle = C.ink;
  g.fillText('ROUILLE', 90, H - 70);
  g.fillStyle = C.teal;
  g.fillText('ACADEMY', 90 + w1, H - 70);
  g.font = '700 22px ' + F.body;
  g.fillStyle = C.muted;
  g.textAlign = 'right';
  g.fillText(String((window.ROUILLE_CONFIG && window.ROUILLE_CONFIG.siteUrl) || location.host).replace(/^https?:\/\//, '').replace(/\/$/, ''), W - 60, H - 70);
  return new Promise((ok) => cv.toBlob(ok, 'image/png'));
}

async function sharePostcard(btn, kicker, title, line) {
  const label = btn.textContent;
  btn.disabled = true;
  try {
    const blob = await drawPostcard(kicker, title, line);
    const file = new File([blob], 'rouille-academy-carte.png', { type: 'image/png' });
    if (navigator.canShare && navigator.canShare({ files: [file] })) {
      try {
        await navigator.share({ files: [file], title: 'Rouille Academy', text: title + ' : ' + line });
        return;
      } catch (err) {
        if (err && err.name === 'AbortError') return;
      }
    }
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = file.name;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
    toast(esc(t('postcard.done')));
  } finally {
    btn.disabled = false;
    btn.textContent = label;
  }
}
/** Un bouton « carte postale » prêt à poser dans une page. */
function postcardButton(kicker, title, line) {
  const b = h('<button class="btn" type="button">' + esc(t('postcard.button')) + '</button>');
  b.onclick = () => sharePostcard(b, kicker, title, line);
  return b;
}

async function drawDiploma(name, s, f) {
  const W = 2480, H = 1754;
  const css = getComputedStyle(document.documentElement);
  const tok = (n) => css.getPropertyValue(n).trim();
  const C = { paper: tok('--diploma-paper'), ink: tok('--diploma-ink'), muted: tok('--diploma-muted'), teal: tok('--diploma-teal'), gold: tok('--diploma-gold'), red: tok('--diploma-red') };
  const F = { display: tok('--font-display'), body: tok('--font-body'), pixel: tok('--font-outlier') };
  await Promise.all(['400 120px ' + F.display, '400 40px ' + F.body, '700 40px ' + F.body, '700 60px ' + F.pixel].map((x) => document.fonts.load(x).catch(() => {})));

  const cv = document.createElement('canvas');
  cv.width = W;
  cv.height = H;
  const g = cv.getContext('2d');
  const center = (txt, y, font, color) => { g.font = font; g.fillStyle = color; g.textAlign = 'center'; g.fillText(txt, W / 2, y); };
  const fit = (txt, max, size, family, weight = '400') => {
    while (size > 40) { g.font = weight + ' ' + size + 'px ' + family; if (g.measureText(txt).width <= max) break; size -= 4; }
    return weight + ' ' + size + 'px ' + family;
  };

  // papier et trame de points
  g.fillStyle = C.paper;
  g.fillRect(0, 0, W, H);
  g.fillStyle = C.ink;
  g.globalAlpha = 0.05;
  for (let y = 150; y < H - 140; y += 36) for (let x = 150; x < W - 140; x += 36) g.fillRect(x, y, 4, 4);
  g.globalAlpha = 1;

  // cadre d'arcade : bande turquoise aux coins en escalier, filet doré à l'intérieur
  const o = 56, band = 30;
  g.fillStyle = C.teal;
  g.fillRect(o, o, W - 2 * o, band);
  g.fillRect(o, H - o - band, W - 2 * o, band);
  g.fillRect(o, o, band, H - 2 * o);
  g.fillRect(W - o - band, o, band, H - 2 * o);
  g.fillStyle = C.paper;
  for (const [cx, cy, dx, dy] of [[o, o, 1, 1], [W - o, o, -1, 1], [o, H - o, 1, -1], [W - o, H - o, -1, -1]]) {
    g.fillRect(cx - (dx < 0 ? band : 0), cy - (dy < 0 ? band : 0), band, band);
  }
  g.fillStyle = C.teal;
  for (const [cx, cy, dx, dy] of [[o, o, 1, 1], [W - o, o, -1, 1], [o, H - o, 1, -1], [W - o, H - o, -1, -1]]) {
    g.fillRect(cx + dx * band - (dx < 0 ? band : 0), cy + dy * band - (dy < 0 ? band : 0), band, band);
  }
  g.strokeStyle = C.gold;
  g.lineWidth = 8;
  g.strokeRect(o + band + 36, o + band + 36, W - 2 * (o + band + 36), H - 2 * (o + band + 36));

  // Ferris et le nom du site
  const crab = new Image();
  crab.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(CRAB.replace('<svg ', '<svg xmlns="http://www.w3.org/2000/svg" ').replace('fill="currentColor"', 'fill="' + C.teal + '" width="240" height="240"'));
  await crab.decode().catch(() => {});
  if (crab.complete && crab.naturalWidth) g.drawImage(crab, W / 2 - 75, 185, 150, 150);
  g.font = '400 60px ' + F.display;
  const w1 = g.measureText('ROUILLE').width, w2 = g.measureText('ACADEMY').width;
  g.textAlign = 'left';
  g.fillStyle = C.ink;
  g.fillText('ROUILLE', W / 2 - (w1 + w2) / 2, 400);
  g.fillStyle = C.teal;
  g.fillText('ACADEMY', W / 2 - (w1 + w2) / 2 + w1, 400);

  // titre, avec le léger décalage de couleurs des titres du site
  const title = t('site.diploma_title').toUpperCase();
  const tf = fit(title, W - 600, 180, F.display);
  center(title, 626, tf, C.red);
  g.globalAlpha = 0.9;
  center(title, 626, tf, C.teal);
  g.globalAlpha = 1;
  g.save();
  g.translate(-5, 0);
  center(title, 626, tf, C.red);
  g.restore();
  g.save();
  g.translate(5, 0);
  center(title, 626, tf, C.teal);
  g.restore();
  center(title, 626, tf, C.ink);
  center(t('site.diploma_sub'), 712, '700 46px ' + F.body, C.ink);

  // la personne
  center(t('site.diploma_to'), 846, '400 40px ' + F.body, C.muted);
  const nf = fit(name, W - 700, 136, F.display);
  center(name, 1000, nf, C.ink);
  g.font = nf;
  const nw = Math.min(g.measureText(name).width + 120, W - 600);
  g.fillStyle = C.gold;
  g.fillRect(W / 2 - nw / 2, 1036, nw, 10);
  center(t('site.diploma_line', { chapters: lessons().length, projects: projects().length, done: f.done }), 1130, '400 40px ' + F.body, C.ink);

  // les chiffres, en cases d'arcade
  const cells = [[String(s.xp), 'XP'], [String(s.level), t('site.diploma_level')], [f.defis + '/' + f.defisMax, t('site.diploma_defis')], [f.badges + '/' + f.badgesMax, t('site.diploma_badges')]];
  const cw = 360, ch = 150, gap = 44, x0 = W / 2 - (cells.length * cw + (cells.length - 1) * gap) / 2, y0 = 1210;
  cells.forEach(([big, small], i) => {
    const x = x0 + i * (cw + gap);
    g.fillStyle = C.gold;
    g.fillRect(x + 10, y0 + 10, cw, ch);
    g.fillStyle = C.paper;
    g.fillRect(x, y0, cw, ch);
    g.strokeStyle = C.ink;
    g.lineWidth = 6;
    g.strokeRect(x, y0, cw, ch);
    g.textAlign = 'center';
    g.fillStyle = C.ink;
    g.font = fit(big, cw - 40, 64, F.pixel, '700');
    g.fillText(big, x + cw / 2, y0 + 82);
    g.font = '700 30px ' + F.body;
    g.fillStyle = C.muted;
    g.fillText(small, x + cw / 2, y0 + 126);
  });

  // date, adresse du site, sceau
  const date = new Date().toLocaleDateString(S.lang === 'fr' ? 'fr-FR' : 'en-GB', { day: 'numeric', month: 'long', year: 'numeric' });
  g.textAlign = 'left';
  g.font = '700 36px ' + F.body;
  g.fillStyle = C.ink;
  g.fillText(t('site.diploma_date', { date }), 250, 1548);
  const url = ((window.ROUILLE_CONFIG && window.ROUILLE_CONFIG.siteUrl) || location.href.split('#')[0]).replace(/^https?:\/\//, '').replace(/\/$/, '');
  center(url, 1548, '400 30px ' + F.body, C.muted);
  const sx = W - 360, sy = 1520, r = 104;
  g.beginPath();
  g.arc(sx, sy, r, 0, Math.PI * 2);
  g.fillStyle = C.gold;
  g.fill();
  g.beginPath();
  g.arc(sx, sy, r - 16, 0, Math.PI * 2);
  g.setLineDash([10, 10]);
  g.strokeStyle = C.paper;
  g.lineWidth = 5;
  g.stroke();
  g.setLineDash([]);
  g.textAlign = 'center';
  g.fillStyle = C.ink;
  g.font = '700 44px ' + F.pixel;
  g.fillText('RUST', sx, sy - 4);
  g.font = '700 32px ' + F.pixel;
  g.fillText('100%', sx, sy + 40);
  return cv;
}

/** Un PDF d'une page A4 paysage qui contient une seule image JPEG, pleine page. */
function jpegPdf(jpeg, w, h) {
  const enc = new TextEncoder();
  const parts = [], offs = [];
  let len = 0;
  const push = (x) => { const b = typeof x === 'string' ? enc.encode(x) : x; parts.push(b); len += b.length; };
  const obj = (n, body, stream) => {
    offs[n] = len;
    push(n + ' 0 obj\n' + body);
    if (stream) { push('\nstream\n'); push(stream); push('\nendstream'); }
    push('\nendobj\n');
  };
  const PW = 842, PH = 595;
  const draw = enc.encode('q ' + PW + ' 0 0 ' + PH + ' 0 0 cm /Im0 Do Q');
  push('%PDF-1.4\n');
  obj(1, '<< /Type /Catalog /Pages 2 0 R >>');
  obj(2, '<< /Type /Pages /Kids [3 0 R] /Count 1 >>');
  obj(3, '<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ' + PW + ' ' + PH + '] /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>');
  obj(4, '<< /Type /XObject /Subtype /Image /Width ' + w + ' /Height ' + h + ' /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length ' + jpeg.length + ' >>', jpeg);
  obj(5, '<< /Length ' + draw.length + ' >>', draw);
  obj(6, '<< /Title (Rouille Academy) /Producer (Rouille Academy) >>');
  const xref = len;
  push('xref\n0 7\n0000000000 65535 f \n' + offs.slice(1).map((n) => String(n).padStart(10, '0') + ' 00000 n \n').join(''));
  push('trailer\n<< /Size 7 /Root 1 0 R /Info 6 0 R >>\nstartxref\n' + xref + '\n%%EOF\n');
  return new Blob(parts, { type: 'application/pdf' });
}

/**
 * Partager un texte et son lien. Sur téléphone, la feuille de partage reçoit tout dans le texte (certaines
 * applis ne gardent que le champ url). Sur ordinateur, on copie : la fenêtre de partage de Windows ne garde
 * que le lien et perd la grille.
 */
async function shareText(text, url, copied) {
  const all = text + '\n' + url;
  if (navigator.share && matchMedia('(pointer: coarse)').matches) {
    try {
      await navigator.share({ title: 'Rouille Academy', text: all });
      return;
    } catch (err) {
      if (err && err.name === 'AbortError') return;
    }
  }
  try {
    await navigator.clipboard.writeText(all);
    toast(esc(copied));
  } catch (_) {
    toast(esc(text + ' ' + url), 8000);
  }
}

async function shareEnd(s, f) {
  const url = (window.ROUILLE_CONFIG && window.ROUILLE_CONFIG.siteUrl) || location.href.split('#')[0];
  const text = t('site.fin_share_text', { done: f.done, badges: f.badges, level: s.level });
  return shareText(text, url, t('site.fin_copied'));
}

// ------------------------------------------------------------------ accueil

function pageHome() {
  const nx = nextExercise();
  const nxCh = nx && S.course.chapters.find((c) => c.id === nx.chapter);
  const defis = (S.course.defis || []).length;
  app.innerHTML =
    '<section class="hero"><div class="container hero-grid">' +
    '<div class="hero-text"><h1>' + esc(t('site.hero_title')) + '</h1>' +
    '<p class="lead">' + esc(t('site.hero_lead')) + '</p>' +
    '<div class="actions"><a class="btn primary" href="#/parcours" data-start>' + esc(t('site.start')) + '</a>' +
    '<a class="btn" href="#/defis">' + esc(t('site.nav.defis')) + '</a></div></div>' +
    replayHtml() + '</div></section>' +

    '<section class="live" aria-labelledby="live-h"><div class="container live-in">' +
    '<div class="live-text"><h2 id="live-h">' + esc(t('site.home_next_title')) + '</h2>' +
    (nx ? '<p class="lead">' + esc(t('site.home_next_line')) + '</p>' +
      (nxCh ? '<a class="chapter-link" href="#/c/' + esc(nxCh.id) + '/' + esc(nx.id) + '">' + esc(t('site.home_next_chapter', { title: nxCh.title })) + '</a>' : '')
      : '<p class="lead">' + esc(t('all_done')) + '</p>') +
    '</div><div id="live-ex"></div></div></section>' +

    bugHomeHtml() +

    '<section class="band section tight"><div class="container">' + scoreHtml() + '</div></section>' +

    '<section class="section" aria-labelledby="ch-h"><div class="container">' +
    '<div class="head"><h2 id="ch-h">' + esc(t('site.chapters')) + '</h2><p class="lead">' + esc(t('site.path_lead')) + '</p></div>' +
    pathMap(lessons(), true) +
    '<p class="menu-all"><a class="btn" href="#/parcours">' + esc(t('site.chapters_all', { n: lessons().length })) + '</a></p></div></section>' +

    (defis ? '<section class="ember section tight"><div class="container ember-in">' +
      '<p class="display">' + esc(t('site.defis_band', { n: defis })) + '</p>' +
      '<a class="btn" href="#/defis">' + esc(t('site.defis_cta')) + '</a></div></section>' : '') +

    (projects().length ? '<section class="section" aria-labelledby="pj-h"><div class="container side-rows">' +
      '<div class="head"><h2 id="pj-h">' + esc(t('site.projects')) + '</h2><p class="lead">' + esc(t('site.projects_lead')) + '</p></div>' +
      pathMap(projects(), true) + '</div></section>' : '') +

    '<section class="section band" aria-labelledby="lo-h"><div class="container home-local">' +
    '<div class="head"><h2 id="lo-h">' + esc(t('site.home_local_title')) + '</h2><p class="lead">' + esc(t('site.home_local_line')) + '</p>' +
    '<pre class="code"><code>' + esc('git clone ' + REPO + '.git\ncd rouille-academy\ncargo rouille site') + '</code></pre></div>' +
    compareHtml() + '</div></section>';
  if (nx) $('#live-ex').appendChild(exerciseCard(nx, true));
  playReplay();
}

/** Deux joueurs : la version en ligne et la version installée, ligne à ligne. */
function compareHtml() {
  const rows = [
    ['site.cmp_check', 'site.cmp_check_online', 'site.cmp_check_home'],
    ['site.cmp_progress', 'site.cmp_progress_online', 'site.cmp_progress_home'],
    ['site.cmp_editor', 'site.cmp_no', 'site.local_vscode_line'],
  ];
  const side = (key, col, cls) => '<div class="player ' + cls + '"><h3>' + esc(t(key)) + '</h3><dl>' +
    rows.map((r) => '<div><dt>' + esc(t(r[0])) + '</dt><dd>' + esc(t(r[col])) + '</dd></div>').join('') + '</dl></div>';
  return '<div class="players">' + side('site.cmp_online', 1, 'p1') + side('site.cmp_home', 2, 'p2') + '</div>';
}

// ------------------------------------------------------------------ démo du hero

/**
 * La boucle d'apprentissage en trois étapes, sur le vrai exercice variables1 :
 * le compilateur bloque, Ferris explique, tu corriges. Les onglets avancent seuls et se cliquent.
 */
function replayHtml() {
  const e = S.errors.E0425 || { title: 'E0425', explain: '', fix: '' };
  const code = (line2, cls) => '<pre class="replay-code"><code>' +
    highlight('fn la_reponse() -> i32 {') + '\n' +
    '<span class="hl ' + cls + '">' + highlight(line2) + '</span>\n' +
    highlight('    x + 2') + '\n}</code></pre>';
  const steps = [
    [t('site.step1'), code('    x = 40;', 'bad') +
      '<p class="replay-msg bad">' + esc(t('site.replay_err', { code: 'E0425', title: e.title })) + '</p>'],
    [t('site.step2'), '<div class="replay-ferris">' + CRAB + '<div><b>' + esc(e.title) + '</b><p>' + inline(e.explain) + '</p>' +
      '<p class="fix">' + inline(e.fix) + '</p></div></div>'],
    [t('site.step3'), code('    let x = 40;', 'good') +
      '<p class="replay-msg good"><span>' + esc(t('res.success', { id: 'variables1' })) + '</span><b>+10 XP</b></p>'],
  ];
  return '<figure class="replay" aria-label="' + esc(t('site.replay_label')) + '">' +
    '<div class="replay-tabs" role="tablist">' + steps.map(([label], i) =>
      '<button type="button" role="tab" id="rp-tab-' + i + '" aria-controls="rp-panel-' + i + '" aria-selected="' + (i === 0) + '"' + (i ? ' tabindex="-1"' : '') + '>' +
      '<span class="n">' + (i + 1) + '</span>' + esc(label) + '</button>').join('') + '</div>' +
    '<div class="replay-track" aria-hidden="true"><i></i></div>' +
    '<div class="replay-panels">' + steps.map(([, html], i) =>
      '<div class="replay-panel" role="tabpanel" id="rp-panel-' + i + '" aria-labelledby="rp-tab-' + i + '"' + (i ? ' inert' : '') + '>' + html + '</div>').join('') + '</div></figure>';
}

function playReplay() {
  const fig = $('.replay');
  if (!fig) return;
  const tabs = [...fig.querySelectorAll('[role="tab"]')];
  const panels = [...fig.querySelectorAll('[role="tabpanel"]')];
  const track = $('.replay-track i', fig);
  const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const STEP = 3200;
  let cur = 0;
  let timer = null;
  const show = (i, auto) => {
    cur = i;
    tabs.forEach((b, k) => {
      b.setAttribute('aria-selected', k === i);
      b.tabIndex = k === i ? 0 : -1;
      b.classList.toggle('seen', k < i);
    });
    panels.forEach((p, k) => {
      p.classList.toggle('on', k === i);
      p.inert = k !== i;
    });
    track.style.animation = 'none';
    void track.offsetWidth;
    track.style.animation = auto && !still ? '' : 'none';
    track.style.transform = auto && !still ? '' : 'scaleX(' + (i + 1) / tabs.length + ')';
  };
  const stop = () => { clearInterval(timer); timer = null; };
  tabs.forEach((b, i) => {
    b.onclick = () => { stop(); show(i, false); };
    b.onkeydown = (ev) => {
      const d = ev.key === 'ArrowRight' ? 1 : ev.key === 'ArrowLeft' ? -1 : 0;
      if (!d) return;
      ev.preventDefault();
      stop();
      const n = (cur + d + tabs.length) % tabs.length;
      show(n, false);
      tabs[n].focus();
    };
  });
  fig.style.setProperty('--step', STEP + 'ms');
  fig.classList.add('live');
  show(0, true);
  if (still) return;
  timer = setInterval(() => {
    if (!fig.isConnected) return stop();
    show((cur + 1) % tabs.length, true);
  }, STEP);
}

function badgesHtml(stats = S.stats) {
  return '<ul class="badges">' + (stats.badges || []).map((b) =>
    '<li class="well badge ' + (b.unlocked ? 'on' : 'locked') + '"><b>' + esc(b.name) + '</b><small>' + esc(b.desc) + '</small></li>'
  ).join('') + '</ul>';
}

function pageHead(title, lead) {
  return '<div class="page-head"><h1 class="h-page">' + esc(title) + '</h1>' + (lead ? '<p class="lead">' + lead + '</p>' : '') + '</div>';
}

/** Après la ligne d'arrivée : la Saison 2, des projets ouverts et les défis de la communauté. */
function season2Html() {
  const chs = season2();
  if (!chs.length) return '';
  return '<section class="season2" aria-labelledby="s2-h"><div class="head"><h2 id="s2-h">' + esc(t('s2.title')) + '</h2><p class="lead">' + esc(t('s2.lead')) + '</p></div>' +
    pathMap(chs) + '<p class="s2-community"><a class="btn" href="#/communaute">' + esc(t('comm.title')) + '</a></p></section>';
}

/** Le dernier repère de la carte : la ligne d'arrivée, ouverte quand tout est fini. */
function finishLine() {
  const left = courseExercises().filter((e) => !isDone(e.id)).length;
  return '<div class="finish' + (left ? '' : ' won') + '"><h2>' + esc(t('site.fin_todo_title')) + '</h2>' +
    (left ? '<p class="muted">' + esc(t('site.fin_todo', { n: left })) + '</p>'
      : '<a class="btn primary" href="#/fin">' + esc(t('site.fin_go')) + '</a>') + '</div>';
}

function pagePath() {
  app.innerHTML = '<div class="container page">' + pageHead(t('site.nav.path'), esc(t('site.path_lead'))) + pathMap(lessons()) +
    '<div class="head" style="margin-top:var(--section-gap-s)"><h2>' + esc(t('site.projects')) + '</h2><p class="lead">' + esc(t('site.projects_lead')) + '</p></div>' +
    pathMap(projects()) + finishLine() + season2Html() + '</div>';
  scrollToHere();
}

function pageProfile(focus) {
  if (!S.stats && S.mode !== 'static') return pageHome();
  // Le profil montre toujours TA progression, même à zéro (jamais les chiffres du cours).
  const stats = S.stats || staticStats(true);
  const quiz = (stats.progress && stats.progress.quiz) || {};
  const end = pathComplete() ? '<p class="end-link"><a class="btn primary" href="#/fin">' + esc(t('site.fin_go')) + '</a></p>' : '';
  const fz = freezeState();
  const streakBox = '<section class="well streak-box" aria-labelledby="streak-h"><div><h2 id="streak-h">' + esc(t('streak.title')) + '</h2>' +
    '<p class="streak-n"><span class="figure">' + (stats.streak || 0) + '</span> ' + esc(t('streak.days')) + '</p>' +
    (S.mode === 'static' ? '<p class="muted">' + esc(t('streak.freezes', { n: fz.n, max: FREEZE_MAX })) + '</p>' : '') + '</div>' + reminderHtml() + '</section>';
  app.innerHTML = '<div class="container page">' + pageHead(t('site.profile')) + end + accountSection() + scoreHtml(stats) + streakBox +
    '<div class="head" style="margin-top:var(--space-3xl)"><h2>' + esc(t('site.quiz')) + '</h2></div>' +
    (Object.keys(quiz).length ? '<ul class="quizlist">' + Object.entries(quiz).map(([id, q]) => {
      const ch = S.course.chapters.find((c) => c.id === id);
      return '<li><span>' + esc(ch ? ch.title : id) + '</span><b>' + q.best + '/' + q.total + '</b></li>';
    }).join('') + '</ul>' : '<p class="muted">' + esc(t('site.no_quiz')) + '</p>') +
    ((stats.badges || []).length ? '<div class="head" style="margin-top:var(--space-3xl)"><h2>' + esc(t('badges')) +
      ' <small class="muted">' + stats.badges.filter((b) => b.unlocked).length + '/' + stats.badges.length + '</small></h2></div>' + badgesHtml(stats) : '') + wearHtml() + '</div>';
  bindReminder(app);
  bindWear(app);
  // le lien vers la page d'admin, seulement pour le compte admin (la base le dit)
  isAdmin().then((ok) => {
    const head = $('.page-head', app);
    if (ok && head && !$('#adm-link')) head.insertAdjacentHTML('beforeend', '<p id="adm-link"><a class="btn small" href="#/admin">' + esc(t('adm.title')) + '</a></p>');
  });
  // lien « Recevoir aussi un rappel hors du site » de la cloche : droit au réglage
  if (focus === 'rappel') {
    const f = $('[data-reminder]', app);
    if (f) {
      f.scrollIntoView({ block: 'center' });
      const b = $('[data-push]', f) || $('input', f);
      if (b) b.focus({ preventScroll: true });
    }
  }
  const row = h('<p class="postcard-row"></p>');
  row.appendChild(postcardButton(t('postcard.level'), t('level') + ' ' + stats.level + ' : ' + stats.level_title, t('postcard.level_line', { xp: stats.xp, done: stats.done, streak: stats.streak || 0 })));
  const sb = $('.streak-box', app);
  if (sb) sb.after(row);
}

// ------------------------------------------------------------------ classement

function levelOf(xp) {
  let level = 0;
  while (level + 1 < LEVELS.length && xp >= LEVELS[level + 1]) level++;
  return level;
}

// ------------------------------------------------------------------ golf Rust

/**
 * Golf Rust : chaque semaine (du lundi au dimanche), un défi du cours et une contrainte qui tourne (le plus
 * court, sans clone, sans unwrap, sans boucle for). Score : le nombre de caractères du code, sans espaces ni
 * commentaires. Les solutions des autres s'ouvrent quand la semaine est finie.
 */
const GOLF_EPOCH = Date.UTC(2026, 10, 30); // lundi : semaine n° 1
const GOLF_RULES = ['short', 'no_clone', 'no_unwrap', 'no_for'];
/** Numéro de la semaine de golf d'un jour (AAAA-MM-JJ), du lundi au dimanche. */
function golfWeek(day) {
  const [y, m, d] = day.split('-').map(Number);
  return Math.max(1, Math.floor((Date.UTC(y, m - 1, d) - GOLF_EPOCH) / (7 * 864e5)) + 1);
}
/** Le code compté : sans les commentaires de ligne ni les espaces. */
function golfStrip(code) {
  return String(code).replace(/\/\/[^\n]*/g, '');
}
function golfScore(code) {
  return golfStrip(code).replace(/\s+/g, '').length;
}
/** La contrainte de la semaine est-elle enfreinte ? Renvoie le mot fautif, sinon ''. */
function golfBroken(code, rule) {
  const c = golfStrip(code);
  const m = rule === 'no_clone' ? /\b(clone|to_owned|cloned)\b/.exec(c)
    : rule === 'no_unwrap' ? /\b(unwrap|expect)\b/.exec(c)
      : rule === 'no_for' ? /\bfor\s+(?:\w+|\([^)]*\)|_)\s+in\b/.exec(c) : null;
  return m ? m[0] : '';
}

function golfToday() {
  const list = S.course.defis || [];
  if (!list.length) return null;
  const week = golfWeek(dayKey(new Date()));
  return { week, defi: list[(week - 1) % list.length], rule: GOLF_RULES[(week - 1) % GOLF_RULES.length] };
}
function golfBest(week) {
  const g = local.get('golf', {});
  return (g && g[week]) || null;
}
function golfRow(r, i, showCode) {
  return '<li class="hs-row' + (Number(r.rang) <= 3 ? ' r' + Number(r.rang) : '') + (r.moi ? ' me' : '') + '" style="--i:' + Math.min(i, 20) + '">' +
    '<span class="hs-rank">' + Number(r.rang) + '</span>' + rankFace(r) +
    '<span class="hs-name"><span class="hs-who"><b>' + esc(r.pseudo) + '</b>' + (r.moi ? '<span class="rank-you">' + esc(t('site.rank_you')) + '</span>' : '') + '</span></span>' +
    '<span class="hs-bar" aria-hidden="true"></span>' +
    '<span class="hs-xp">' + Number(r.chars) + '<small> ' + esc(t('golf.chars_short')) + '</small></span>' +
    (showCode && typeof r.code === 'string' ? '<details class="golf-code"><summary>' + esc(t('golf.see_code')) + '</summary><pre class="code"><code>' + highlight(r.code) + '</code></pre></details>' : '') + '</li>';
}
async function golfBoards(g) {
  const box = $('#golf-boards');
  if (!box || !accountEnabled()) return;
  await Account.ready;
  if (!Account.sb || !$('#golf-boards')) return;
  const [now, last] = await Promise.all([Account.sb.rpc('golf_board', { w: g.week, lim: 20 }), g.week > 1 ? Account.sb.rpc('golf_board', { w: g.week - 1, lim: 20 }) : Promise.resolve({ data: [] })]);
  if (!$('#golf-boards') || now.error || !Array.isArray(now.data)) return;
  const ok = (r) => r && typeof r.pseudo === 'string' && Number.isFinite(r.chars);
  const a = now.data.filter(ok);
  const b = Array.isArray(last.data) ? last.data.filter(ok) : [];
  const hint = !Account.user ? t('bug.rank_guest') : !Account.ranking ? t('bug.rank_join') : '';
  box.innerHTML = '<div class="head"><h2>' + esc(t('golf.board')) + '</h2></div>' + (hint ? '<p class="muted">' + esc(hint) + '</p>' : '') +
    (a.length ? '<ol class="hs golf-hs">' + a.map((r, i) => golfRow(r, i, false)).join('') + '</ol>' : '<p class="lead">' + esc(t('golf.board_empty')) + '</p>') +
    (b.length ? '<div class="head" style="margin-top:var(--space-2xl)"><h2>' + esc(t('golf.last_week')) + '</h2><p class="lead">' + esc(t('golf.last_week_lead')) + '</p></div>' +
      '<ol class="hs golf-hs">' + b.map((r, i) => golfRow(r, i, true)).join('') + '</ol>' : '');
}

async function pageGolf() {
  const g = golfToday();
  if (!g) return pageDefis();
  const best = golfBest(g.week);
  app.innerHTML = '<div class="container page" id="golf"><p><a class="btn small" href="#/defis">' + esc(t('site.all_defis')) + '</a></p>' +
    '<div class="page-head" style="margin-top:var(--space-xl)"><h1 class="h-page">' + esc(t('golf.heading', { n: g.week, title: g.defi.title })) + '</h1>' +
    '<p class="lead">' + esc(t('golf.lead')) + '</p></div>' +
    '<p class="golf-rule"><b>' + esc(t('golf.rule.' + g.rule)) + '</b></p>' +
    '<div class="well brief lesson" id="brief"></div>' +
    '<div class="defi-bar"><span class="golf-count" id="gcount" aria-live="polite"></span><span class="row" id="gbar"></span></div>' +
    '<div class="split"><div id="ged"></div><div class="out" id="gout" aria-live="polite">' + esc(best ? t('golf.your_best', { n: best.chars }) : t('golf.help')) + '</div></div>' +
    '<section class="golf-boards" id="golf-boards"></section></div>';
  let src = '';
  try { src = await (await fetch(asset('course/' + S.lang + '/' + g.defi.file), FRESH)).text(); } catch (e) { return toast(esc(e.message)); }
  if (!$('#golf')) return;
  const md = defiBrief(src);
  if (md) $('#brief').innerHTML = markdown(md); else $('#brief').remove();
  const [starter, tests] = splitTests(src.replace(/^(\/\/[^\n]*\n)+\n?/, ''));
  const out = $('#gout');
  const count = $('#gcount');
  const recount = () => {
    const mine = splitTests(ed.value())[0];
    const bad = golfBroken(mine, g.rule);
    count.innerHTML = '<span class="figure">' + golfScore(mine) + '</span> ' + esc(t('golf.chars')) + (bad ? ' <span class="golf-bad">' + esc(t('golf.broken', { word: bad })) + '</span>' : '');
  };
  const check = async () => {
    const mine = splitTests(ed.value())[0];
    const why = tamperReason(mine);
    if (why) { out.textContent = why; return; }
    const bad = golfBroken(mine, g.rule);
    if (bad) { out.textContent = t('golf.broken', { word: bad }); sfx('ko'); return; }
    bCheck.disabled = true;
    out.innerHTML = esc(t('bug.compiling'));
    try {
      const r = await execute(mine + '\n' + tests, true);
      if (r.status === 'success' && !/FAILED|panicked/.test(r.output) && /test result: ok\. [1-9]\d* passed/.test(r.output)) {
        const chars = golfScore(mine);
        const prev = golfBest(g.week);
        const rec = !prev || chars < prev.chars;
        if (rec) { const all = local.get('golf', {}); all[g.week] = { chars, code: mine }; local.set('golf', all); }
        out.innerHTML = '<div class="result ok"><b>' + esc(t(rec ? 'golf.record' : 'golf.passed', { n: chars, best: prev ? Math.min(prev.chars, chars) : chars })) + '</b></div>';
        sfx(rec ? 'win' : 'coin');
        if (rec) confetti();
        verifyOnServer({ action: 'check', kind: 'golf', id: g.defi.id, week: g.week, code: mine }).then((v) => {
          if (v && v.valid === false) out.insertAdjacentHTML('beforeend', serverRefusedHtml(v.reason));
          if (v) golfBoards(g);
        });
      } else {
        out.innerHTML = runOutputHtml(r);
        sfx('ko');
      }
    } catch (e) {
      out.textContent = e.message;
    }
    bCheck.disabled = false;
  };
  const ed = editor(best ? best.code : starter, check);
  $('#ged').appendChild(ed);
  ed.addEventListener('input', recount);
  recount();
  if (tests) $('#ged').appendChild(h('<details class="tests-ro"><summary>' + esc(t('site.tests_locked')) + '</summary><pre class="code"><code>' + highlight(tests) + '</code></pre></details>'));
  const bCheck = h('<button class="btn primary" type="button">' + esc(t('site.check')) + '</button>');
  bCheck.onclick = check;
  $('#gbar').append(bCheck);
  golfBoards(g);
}

/** L'avatar d'une ligne de classement (GitHub ou Discord seulement), sinon l'initiale du pseudo. */
function rankFace(r) {
  const ok = typeof r.avatar === 'string' && /^https:\/\/(avatars\.githubusercontent\.com|cdn\.discordapp\.com)\/[A-Za-z0-9/._?=&-]+$/.test(r.avatar);
  return ok
    ? '<img class="hs-face" src="' + esc(r.avatar) + '" alt="" width="40" height="40" loading="lazy" referrerpolicy="no-referrer" decoding="async">'
    : '<span class="hs-face" aria-hidden="true">' + esc(Array.from(String(r.pseudo || '?'))[0].toUpperCase()) + '</span>';
}

async function pageRanking() {
  const head = pageHead(t('site.rank_title'), esc(t('site.rank_lead')));
  if (!accountEnabled()) {
    app.innerHTML = '<div class="container page">' + head + '<p class="lead">' + esc(t('site.rank_offline')) + '</p></div>';
    return;
  }
  app.innerHTML = '<div class="container page rank-page">' + head + loadingHtml() + '</div>';
  const here = location.hash;
  await Account.ready;
  if (location.hash !== here) return;
  const box = $('.rank-page');
  const fail = () => { box.innerHTML = head + '<p class="lead">' + esc(t('site.rank_error')) + '</p>'; };
  if (!Account.sb) return fail();
  const [top, mine] = await Promise.all([
    Account.sb.rpc('leaderboard', { lim: 50 }),
    Account.user && Account.ranking ? Account.sb.rpc('my_rank') : Promise.resolve({ data: null }),
  ]);
  if (location.hash !== here) return;
  if (top.error || !Array.isArray(top.data)) return fail();
  const rows = top.data.filter((r) => r && typeof r.pseudo === 'string' && Number.isFinite(r.xp));
  const me = Array.isArray(mine.data) && mine.data[0] ? mine.data[0] : null;

  // Ta place, ou comment entrer dans le classement
  let card;
  if (!Account.user) {
    card = '<p>' + esc(t('site.rank_guest')) + '</p><div class="rank-actions"><button class="btn primary" type="button" data-login>' + esc(t('site.rank_login')) + '</button></div>';
  } else if (Account.ranking === null) {
    card = '<p>' + esc(t('site.rank_error')) + '</p>';
  } else if (!Account.pseudo) {
    card = '<p>' + esc(t('site.rank_no_pseudo')) + '</p><div class="rank-actions"><button class="btn primary" type="button" data-pseudo>' + esc(t('site.rank_pseudo_btn')) + '</button></div>';
  } else if (!Account.ranking) {
    card = '<p>' + esc(t('site.rank_join_line')) + '</p><div class="rank-actions"><button class="btn primary" type="button" data-rank="on">' + esc(t('site.rank_join')) + '</button></div>';
  } else if (me) {
    const seen = local.get('rank_seen', 0);
    local.set('rank_seen', me.rang);
    const gap = me.devant ? me.devant_xp - me.xp + 1 : 0;
    const second = !me.devant && rows[1] && !rows[1].moi ? rows[1] : null;
    const goal = me.devant ? t('site.rank_gap', { n: gap, pseudo: me.devant })
      : second ? t('site.rank_ahead', { n: me.xp - second.xp, pseudo: second.pseudo }) : t('site.rank_top');
    // la jauge : ton XP face à celle de la personne juste devant (ou de la deuxième, si tu mènes)
    const [a, b, other] = me.devant ? [me.xp, me.devant_xp, me.devant] : second ? [me.xp, second.xp, second.pseudo] : [0, 0, ''];
    const race = other ? '<div class="race" aria-hidden="true"><span class="race-me">' + esc(t('site.rank_you')) + ' <b>' + a + '</b></span>' +
      '<span class="race-track"><i style="transform:scaleX(' + Math.min(1, a / Math.max(1, a, b)).toFixed(3) + ')"></i>' +
      '<i class="race-them" style="transform:scaleX(' + Math.min(1, b / Math.max(1, a, b)).toFixed(3) + ')"></i></span>' +
      '<span class="race-them-label">' + esc(other) + ' <b>' + b + '</b></span></div>' : '';
    card = '<p class="rank-place"><span class="figure">' + me.rang + '</span><small>' + esc(t('site.rank_of', { total: me.inscrits })) + '</small></p>' +
      '<div class="rank-text"><p class="rank-goal">' + esc(goal) + '</p>' + race +
      (seen && seen !== me.rang ? '<p class="muted">' + esc(t('site.rank_last', { n: seen })) + '</p>' : '') +
      '<div class="rank-actions"><a class="btn primary" href="#/parcours">' + esc(t('site.rank_play')) + '</a><a class="btn" href="#/defis">' + esc(t('site.nav.defis')) + '</a></div></div>';
  } else {
    card = '<p>' + esc(t('site.rank_zero')) + '</p><div class="rank-actions"><a class="btn primary" href="#/parcours">' + esc(t('site.rank_play')) + '</a></div>';
  }

  // Le tableau des scores, façon borne d'arcade : une ligne par joueur, une jauge à l'échelle du premier.
  const best = rows.length ? Math.max(1, rows[0].xp) : 1;
  const face = rankFace;
  const row = (r, i) => '<li class="hs-row' + (Number(r.rang) <= 3 ? ' r' + Number(r.rang) : '') + (r.moi ? ' me' : '') + '" style="--i:' + Math.min(i, 20) + '">' +
    '<span class="hs-rank">' + Number(r.rang) + '</span>' + face(r) +
    '<span class="hs-name"><span class="hs-who"><b>' + esc(r.pseudo) + '</b>' + (r.moi ? '<span class="rank-you">' + esc(t('site.rank_you')) + '</span>' : '') + '</span>' +
    '<small>' + esc(t('level')) + ' ' + levelOf(r.xp) + '</small></span>' +
    '<span class="hs-bar" aria-hidden="true"><i style="transform:scaleX(' + (r.xp / best).toFixed(3) + ')"></i></span>' +
    '<span class="hs-xp">' + r.xp + '<small> XP</small></span></li>';
  box.innerHTML = head +
    '<section class="well rank-me" aria-label="' + esc(t('site.rank_mine')) + '">' + card + '</section>' +
    (Account.user && Account.ranking && Account.pseudo
      ? '<div class="rank-sync" hidden><p class="muted">' + esc(t('site.rank_verified')) + '</p><p class="row"><button class="btn small" type="button" data-rank-sync>' + esc(t('site.rank_sync')) + '</button><span class="rank-sync-msg muted" aria-live="polite"></span></p></div>'
      : '') +
    (rows.length ? '<ol class="hs">' + rows.map(row).join('') + '</ol>' : '<p class="lead">' + esc(t('site.rank_empty')) + '</p>') +
    '<section class="season" id="season" aria-live="polite"></section>';
  showPastSync();
  seasonSection();
}

/**
 * La saison du mois : un classement par ligue (Acier, Rouille, Bronze), remis à zéro le 1er. Rien d'affiché
 * tant que la base n'a pas la fonction season_board (schema.sql pas encore relancé).
 */
const LEAGUES = ['bronze', 'rust', 'steel'];
async function seasonSection() {
  const box = $('#season');
  if (!box || !Account.sb) return;
  const { data, error } = await Account.sb.rpc('season_board', { lim: 20 });
  if (!$('#season') || error || !Array.isArray(data)) return;
  const rows = data.filter((r) => r && typeof r.pseudo === 'string' && Number.isFinite(r.xp) && [0, 1, 2].includes(Number(r.tier)));
  const month = new Date().toLocaleDateString(S.lang === 'fr' ? 'fr-FR' : 'en-GB', { month: 'long' });
  const mine = rows.find((r) => r.moi);
  const row = (r, i, best) => '<li class="hs-row' + (Number(r.rang) <= 3 ? ' r' + Number(r.rang) : '') + (r.moi ? ' me' : '') + '" style="--i:' + Math.min(i, 20) + '">' +
    '<span class="hs-rank">' + Number(r.rang) + '</span>' + rankFace(r) +
    '<span class="hs-name"><span class="hs-who"><b>' + esc(r.pseudo) + '</b>' + (r.moi ? '<span class="rank-you">' + esc(t('site.rank_you')) + '</span>' : '') + '</span></span>' +
    '<span class="hs-bar" aria-hidden="true"><i style="transform:scaleX(' + (r.xp / best).toFixed(3) + ')"></i></span>' +
    '<span class="hs-xp">' + r.xp + '<small> XP</small></span></li>';
  const leagues = [2, 1, 0].map((tier) => {
    const list = rows.filter((r) => Number(r.tier) === tier);
    if (!list.length) return '';
    const best = Math.max(1, list[0].xp);
    return '<div class="league league-' + LEAGUES[tier] + '"><h3>' + esc(t('season.league.' + LEAGUES[tier])) + '</h3><ol class="hs">' + list.map((r, i) => row(r, i, best)).join('') + '</ol></div>';
  }).join('');
  box.innerHTML = '<div class="head"><h2>' + esc(t('season.title', { month })) + '</h2><p class="lead">' + esc(t('season.lead')) + '</p></div>' +
    (mine ? '<p class="season-me">' + esc(t('season.me', { league: t('season.league.' + LEAGUES[Number(mine.tier)]), rank: mine.rang })) + '</p>' : '') +
    (leagues || '<p class="lead">' + esc(t('season.empty')) + '</p>');
}

// ------------------------------------------------------------------ chapitre

async function pageChapter(id, focus) {
  const ch = S.course.chapters.find((c) => c.id === id);
  if (!ch) return pageHome();
  app.dataset.chapter = id;
  app.innerHTML = '<div class="container chapter"><p class="back"><a class="btn small" href="#/parcours">' + esc(t('site.back_map')) + '</a></p>' +
    '<article class="lesson" id="lesson">' + loadingHtml() + '</article>' +
    '<section class="side" id="side" aria-labelledby="side-h"></section><div class="chapter-end" id="chapter-end"></div></div>';
  renderSide(ch, focus);
  let md = '';
  try {
    const r = await fetch(asset('course/' + S.lang + '/' + ch.lesson), FRESH);
    md = r.ok ? await r.text() : '';
  } catch (_) { /* rien */ }
  const lesson = $('#lesson');
  if (!lesson) return;
  lesson.innerHTML = markdown(md || '# ' + ch.title);
  interleave(ch, lesson);
  const h1 = $('h1', lesson);
  const nEx = (ch.exercises || []).length;
  // Avec les exercices dans la leçon, un bouton pour « aller aux exercices » ne sert plus à rien.
  if (h1 && nEx && !$('.ex-stop', lesson)) {
    const head = h('<div class="lesson-head"></div>');
    h1.replaceWith(head);
    const jump = h('<button class="btn small" type="button">' + esc(t('site.to_exercises', { n: nEx })) + '</button>');
    jump.onclick = () => {
      const target = $('.ex.current', app) || $('.ex', app);
      target.scrollIntoView({ behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth', block: 'start' });
      $('.ex-head', target).focus({ preventScroll: true });
    };
    head.append(h1, jump);
  }
  const end = $('#chapter-end');
  const boss = bossHtml(ch);
  if (boss) end.appendChild(h(boss));
  if (chapterDone(ch)) {
    const row = h('<p class="postcard-row"></p>');
    row.appendChild(postcardButton(t('postcard.chapter'), ch.title, t('postcard.chapter_line', { n: (ch.exercises || []).length })));
    end.appendChild(row);
  }
  if ((ch.quiz || []).length) end.appendChild(quizBox(ch));
  const idx = S.course.chapters.indexOf(ch);
  const prev = S.course.chapters[idx - 1];
  const next = S.course.chapters[idx + 1];
  end.appendChild(h('<nav class="pager" aria-label="' + esc(t('site.chapters')) + '">' +
    (prev ? '<a class="well prev" href="#/c/' + esc(prev.id) + '"><small>' + esc(t('site.prev')) + '</small><b>' + esc(prev.title) + '</b></a>' : '') +
    (next ? '<a class="well next" href="#/c/' + esc(next.id) + '"><small>' + esc(t('site.next')) + '</small><b>' + esc(next.title) + '</b></a>' : '') + '</nav>'));
  // Arrivée depuis la carte : on va droit au niveau choisi.
  // arrivée d'ailleurs : on se pose directement sur le niveau, sans défiler depuis le haut
  if (focus) focusChapter(focus, true);
}

/**
 * Cours, exercice, cours, exercice : chaque exercice quitte la liste du bas et vient se placer
 * juste après la partie de la leçon (## n) qu'il met en pratique (champ « after » de course.json).
 */
function interleave(ch, lesson) {
  const side = $('#side');
  const parts = [...lesson.querySelectorAll('h2')];
  const stops = new Map();
  for (const e of ch.exercises || []) {
    const card = side && side.querySelector('.ex[data-ex="' + CSS.escape(e.id) + '"]');
    if (!card || !Number.isInteger(e.after) || e.after < 0 || e.after >= parts.length) continue;
    let stop = stops.get(e.after);
    if (!stop) {
      stop = h('<div class="ex-stop"><p class="ex-stop-label">' + esc(t('site.your_turn')) + '</p></div>');
      const next = parts[e.after + 1];
      if (next) next.before(stop);
      else lesson.append(stop);
      stops.set(e.after, stop);
    }
    stop.append(card);
  }
  if (!stops.size) return;
  lesson.classList.add('flow');
  // la liste du bas n'a plus d'exercices : elle disparaît
  if (!side.querySelector('.ex')) side.innerHTML = '';
}

function renderSide(ch, focus) {
  const side = $('#side');
  const firstOpen = (ch.exercises || []).find((e) => e.id === focus) || (ch.exercises || []).find((e) => !isDone(e.id));
  const n = (ch.exercises || []).length;
  side.innerHTML = n ? '<div class="side-head"><span class="tag ' + (ch.kind === 'project' ? 'project' : '') + '">' + esc(ch.kind === 'project' ? t('site.project') : t('site.chapter')) + '</span>' +
    '<h2 id="side-h">' + esc(t('site.exercises_title', { n })) + '</h2>' + vscodeBar() + '</div>' : '';
  for (const e of ch.exercises || []) side.appendChild(exerciseCard(e, firstOpen && firstOpen.id === e.id));
  side.insertAdjacentHTML('beforeend', staticBanner());
}

function doneTag() {
  return '<span class="tag ok">' + esc(t('site.done_tag')) + '</span>';
}

function exerciseCard(e, current) {
  const done = isDone(e.id);
  const el = h('<div class="ex ' + (current ? 'current open' : '') + '" data-ex="' + esc(e.id) + '">' +
    '<button class="ex-head" type="button" aria-expanded="' + !!current + '"><b>' + esc(e.title || e.id) + '</b><span class="xp">+' + (e.difficulty || 1) * 10 + ' XP</span>' +
    '<span class="st">' + (done ? starsHtml(starsFor(e)) + doneTag() : '') + '<span class="tag">' + esc(t('site.difficulty', { n: e.difficulty || 1 })) + '</span></span></button>' +
    '<div class="ex-body"><div class="file">' + esc(e.file) + (e.tests ? ', tests : ' + esc(e.tests.join(', ')) : '') + '</div>' +
    '<div class="row"></div><pre class="code"><code>…</code></pre><div class="res" aria-live="polite"></div></div></div>');
  const body = $('.ex-body', el);
  const actions = $('.row', body);
  const res = $('.res', body);
  const head = $('.ex-head', el);
  const markDone = () => { const st = $('.st', el); if (!$('.ok', st)) st.insertAdjacentHTML('afterbegin', starsHtml(starsFor(e)) + doneTag()); };
  let loaded = false;
  const load = async () => {
    if (loaded || S.mode === 'static') return;
    loaded = true;
    try {
      let code;
      let abs = '';
      if (S.mode === 'local') {
        const r = await getJSON('/api/exercise/' + encodeURIComponent(e.id));
        code = r.code;
        abs = r.abs_file;
      } else {
        code = await exerciseSource(e.file);
      }
      $('pre code', body).innerHTML = highlight(code);
      if (abs) actions.append(h('<a class="btn small" href="vscode://file/' + encodeURI(abs) + '">' + esc(t('site.open_vscode')) + '</a>'));
    } catch (err) {
      $('pre code', body).textContent = err.message;
    }
  };
  head.onclick = () => {
    el.classList.toggle('open');
    head.setAttribute('aria-expanded', el.classList.contains('open'));
    if (el.classList.contains('open')) load();
  };
  if (current) load();

  if (S.mode === 'local') {
    const bCheck = h('<button class="btn small primary" type="button">' + esc(t('site.check')) + '</button>');
    bCheck.onclick = async () => {
      bCheck.disabled = true;
      res.innerHTML = '<div class="result warn">' + esc(t('checking', { id: e.id })) + '</div>';
      try {
        const r = await post('/api/check/' + encodeURIComponent(e.id));
        res.innerHTML = resultHtml(r);
        sfx(r.status === 'success' ? 'win' : 'ko');
        if (r.status === 'success') {
          confetti();
          rewards(r, true);
          markDone();
          victory(e, r);
        }
      } catch (err) {
        res.innerHTML = '<div class="result ko">' + esc(err.message) + '</div>';
      }
      bCheck.disabled = false;
    };
    const bHint = h('<button class="btn small" type="button">' + esc(t('site.hint')) + '</button>');
    bHint.onclick = async () => {
      const r = await post('/api/hint/' + encodeURIComponent(e.id));
      res.innerHTML = '<div class="result warn">' + esc(r.hint) + '</div>';
    };
    const bSol = h('<button class="btn small" type="button">' + esc(t('site.solution')) + '</button>');
    bSol.onclick = async () => {
      if (!confirm(t('vs.solution_confirm'))) return;
      const r = await post('/api/solution/' + encodeURIComponent(e.id));
      res.innerHTML = '<div class="result warn"><b>' + esc(r.file) + '</b><pre class="code"><code>' + highlight(r.code) + '</code></pre></div>';
    };
    actions.prepend(bCheck, bHint, bSol);
  } else {
    staticExercise(e, el, body, actions, res, markDone);
  }
  if (S.mode === 'static') {
    const vs = h('<p class="vs-open"><a href="' + EXT_URI + '/open?ex=' + encodeURIComponent(e.id) + '">' + esc(t('site.open_vscode')) + '</a>' +
      '<button class="linkish" type="button" data-vscode>' + esc(t('site.vs_how')) + '</button></p>');
    body.appendChild(vs);
  }
  return el;
}

/** Mode statique : l'exercice devient éditable, vérifié par le Playground Rust officiel. */
// Les tests d'un exercice ne sont pas modifiables en ligne : l'éditeur ne montre que le code à corriger,
// et la vérification recolle toujours les tests d'origine. Seul le chapitre « tests » (où l'on écrit
// soi-même les tests) laisse tout le fichier éditable.
const TEST_MARK = /^#\[cfg\(test\)\]/m;
function splitTests(code) {
  const m = TEST_MARK.exec(code);
  return m ? [code.slice(0, m.index).replace(/\s+$/, '') + '\n', code.slice(m.index)] : [code, ''];
}
/** Code envoyé à la vérification : on refuse ce qui permettrait de contourner les tests. */
function tamperReason(code) {
  if (/macro_rules\s*!\s*(assert\w*|debug_assert\w*|panic|unreachable|todo|unimplemented)\b/.test(code)) return t('site.tests_tamper_macro');
  if (/\b(assert\w*|debug_assert\w*)\b(?!\s*!)/.test(code)) return t('site.tests_tamper_macro');
  if (/\b(exit|abort|process|stdout|stderr|Stdout|Stderr|unsafe|extern|backtrace|Backtrace)\b|\bstd\s*::\s*(fs|env|os|net)\b|\b(include_str|include_bytes|include|env|option_env|file|asm|global_asm)\s*!|#\s*\[\s*(no_mangle|export_name|link_section|used)\b/.test(code)) return t('site.tests_tamper_escape');
  if (/#!\s*\[/.test(code)) return t('site.tests_tamper_attr');
  if (/\bmod\s+(tests|etape\d+)\b/.test(code) || /\b(reference_cachee|tests_caches)\b/.test(code)) return t('site.tests_tamper_mod');
  return '';
}

/**
 * Mini-projets en ligne : le Playground ne compile qu'un fichier. On colle donc le lib.rs du joueur,
 * puis chaque fichier de tests de l'étape (tests/etapeN.rs, cumulés) dans un module `etapeN`, où
 * `<projet>::` devient `super::`. Renvoie [tests à afficher, tests à compiler].
 */
async function stepTests(e) {
  const files = await Promise.all((e.tests || []).map(async (name) => {
    const path = 'projets/' + e.package + '/tests/' + name + '.rs';
    return [name, path, await exerciseSource(path)];
  }));
  const crate = new RegExp('\\b' + e.package + '::', 'g');
  const shown = files.map(([, path, src]) => '// ' + path + '\n' + src.replace(/\s+$/, '')).join('\n\n') + '\n';
  const run = files.map(([name, , src]) =>
    '#[cfg(test)]\nmod ' + name + ' {\n#![allow(unused_imports)]\nuse super::*;\n' + src.replace(crate, 'super::') + '\n}').join('\n\n') + '\n';
  return [shown, run];
}

/**
 * La solution d'un exercice (comme Course::solution_rel dans la CLI) : dans la langue affichée
 * quand son code est traduit (course/<langue>/solutions/…), sinon la version française.
 */
async function solutionSource(file) {
  const rel = 'solutions/' + file.replace(/^exercises\//, '');
  if (S.lang !== 'fr') {
    const r = await fetch(asset('course/' + S.lang + '/' + rel), FRESH);
    if (r.ok) return ['course/' + S.lang + '/' + rel, await r.text()];
  }
  const r = await fetch(asset(rel), FRESH);
  if (!r.ok) throw new Error(rel + ' : ' + r.status);
  return [rel, await r.text()];
}

/**
 * Ferris se souvient (répétition espacée) : un exercice qui a résisté (raté au moins une fois, indice ou
 * solution) revient 1, puis 3, puis 7 jours après sa réussite, à refaire en deux minutes. Dans ce navigateur.
 */
const REVIEW_GAPS = [1, 3, 7];
function reviews() {
  const r = local.get('review', {});
  return r && typeof r === 'object' && !Array.isArray(r) ? r : {};
}
function inDays(n) {
  const d = new Date();
  d.setDate(d.getDate() + n);
  return dayKey(d);
}
function scheduleReview(id) {
  const r = reviews();
  if (r[id]) return;
  r[id] = { step: 0, due: inDays(REVIEW_GAPS[0]) };
  local.set('review', r);
}
function dueReviews() {
  const today = dayKey(new Date());
  const r = reviews();
  const all = allExercises();
  return Object.keys(r).filter((id) => r[id].due <= today).map((id) => all.find((e) => e.id === id)).filter((e) => e && e.kind !== 'step');
}
/** Révision réussie : l'écart suivant, ou la notion est acquise. Renvoie vrai si c'était une révision due. */
function reviewPassed(id) {
  const r = reviews();
  const today = dayKey(new Date());
  if (!r[id] || r[id].due > today) return false;
  const step = r[id].step + 1;
  if (step >= REVIEW_GAPS.length) delete r[id];
  else r[id] = { step, due: inDays(REVIEW_GAPS[step]) };
  local.set('review', r);
  const days = new Set(local.get('days', []));
  days.add(today);
  local.set('days', [...days]);
  S.stats = staticStats();
  renderHeader();
  toast('<b>' + esc(t(step >= REVIEW_GAPS.length ? 'review.learned' : 'review.next', { n: REVIEW_GAPS[step] })) + '</b>', 5000);
  return true;
}

/**
 * Révision des erreurs : chaque erreur du compilateur capturée dans le carnet revient 1, 3, 7, 14 puis 30 jours plus
 * tard, trois au plus par jour. Quand un Bug du jour déclenche cette erreur, on le répare ; sinon, on choisit la bonne
 * correction parmi trois. Une erreur ratée revient le lendemain. Dans ce navigateur (rouille.err_review).
 */
const ERR_GAPS = [1, 3, 7, 14, 30];
// l'erreur que déclenche chaque Bug du jour (relevée avec rustc --test, la même en français et en anglais)
const BUG_ERRORS = {
  au_milieu: ['E0277'], boucle_qui_pousse: ['E0502'], collecte: ['E0308'], comparable: ['E0369'], compte_bancaire: ['E0594'],
  compte_mots: ['E0369'], deplace: ['E0382'], emprunt_pousse: ['E0502'], feu_tricolore: ['E0004'], fil: ['E0373'],
  initiale: ['E0277'], moyenne: ['E0277', 'E0308'], plus_long: ['E0106'], point_interrogation: ['E0277', 'E0308', 'E0599'],
  points_egaux: ['E0369'], premiere_lettre: ['E0308'], reference_locale: ['E0515'], salut: ['E0369'], somme_paire: ['E0596'],
  trois_cartes: ['E0382'],
};
function errReviews() {
  const r = local.get('err_review', {});
  return r && typeof r === 'object' && !Array.isArray(r) ? r : {};
}
/** Le Bug du jour qui déclenche cette erreur (celui qui n'en déclenche qu'une de préférence), ou null. */
function bugForError(code) {
  const bugs = (S.course && S.course.bugs) || [];
  const ids = Object.keys(BUG_ERRORS).filter((id) => BUG_ERRORS[id].includes(code) && bugs.some((b) => b.id === id));
  const one = ids.filter((id) => BUG_ERRORS[id].length === 1);
  const pool = one.length ? one : ids;
  return pool.length ? bugs.find((b) => b.id === pool[Math.floor(Math.random() * pool.length)]) : null;
}
/** Les erreurs à revoir aujourd'hui. Celles capturées avant la révision entrent dans le cycle dès aujourd'hui. */
function errDue() {
  const c = notebook();
  const r = errReviews();
  const today = dayKey(new Date());
  let changed = false;
  for (const k of Object.keys(c)) {
    if (!r[k] && S.errors[k] && /^E\d{4}$/.test(k)) { r[k] = { step: 0, due: today }; changed = true; }
  }
  if (changed) local.set('err_review', r);
  return Object.keys(r).filter((k) => r[k].due && r[k].due <= today && S.errors[k] && (S.errors[k].fix || bugForError(k)))
    .sort((a, b) => r[a].due.localeCompare(r[b].due)).slice(0, 3);
}
/** Note le résultat ; renvoie l'écart suivant en jours, 0 si l'erreur est acquise, -1 si elle revient demain. */
function errReviewDone(code, ok) {
  const r = errReviews();
  const step = ok ? ((r[code] && r[code].step) || 0) + 1 : 0;
  if (ok && step >= ERR_GAPS.length) r[code] = { learned: dayKey(new Date()) };
  else r[code] = { step, due: inDays(ok ? ERR_GAPS[step] : 1) };
  local.set('err_review', r);
  if (ok) {
    const days = new Set(local.get('days', []));
    days.add(dayKey(new Date()));
    local.set('days', [...days]);
  }
  return ok ? (step >= ERR_GAPS.length ? 0 : ERR_GAPS[step]) : -1;
}
function testsPassed(r) {
  return r && r.status === 'success' && !/FAILED|panicked/.test(r.output) && /test result: ok\. [1-9]\d* passed/.test(r.output);
}
/** Une carte de révision : réparer le bug qui déclenche l'erreur, ou choisir la bonne correction. */
function errCard(code) {
  const e = S.errors[code];
  const card = h('<article class="well err-card"><div class="err-card-head"><code>' + esc(code) + '</code><small class="tag rarity rarity-' + rarityOf(code) + '">' +
    esc(t('rarity.' + rarityOf(code))) + '</small></div><h3>' + esc(e.title) + '</h3><div class="err-card-body"></div></article>');
  const body = $('.err-card-body', card);
  let over = false;
  const finish = (ok) => {
    if (over) return;
    over = true;
    const n = errReviewDone(code, ok);
    body.insertAdjacentHTML('beforeend', '<div class="result ' + (ok ? 'ok' : 'warn') + '">' + esc(n === 0 ? t('errrev.learned') : n > 0 ? t('errrev.next', { n }) : t('errrev.again')) + '</div>' +
      '<p>' + inline(e.explain) + '</p>' + (e.fix ? '<p class="fix">' + inline(e.fix) + '</p>' : ''));
    sfx(ok ? 'win' : 'ko');
    S.stats = staticStats();
    renderHeader();
  };
  const quiz = () => {
    const others = shuffled(Object.keys(S.errors).filter((k) => k !== code && /^E\d{4}$/.test(k) && S.errors[k].fix)).slice(0, 2);
    const opts = shuffled([code, ...others]);
    body.innerHTML = '<p>' + esc(t('errrev.quiz')) + '</p><div class="err-opts">' +
      opts.map((k) => '<button type="button" class="btn err-opt" data-k="' + esc(k) + '">' + inline(S.errors[k].fix) + '</button>').join('') + '</div>';
    body.querySelectorAll('.err-opt').forEach((b) => b.addEventListener('click', () => {
      body.querySelectorAll('.err-opt').forEach((x) => {
        x.disabled = true;
        if (x.dataset.k === code) x.classList.add('right');
      });
      if (b.dataset.k !== code) b.classList.add('wrong');
      finish(b.dataset.k === code);
    }));
  };
  const bug = bugForError(code);
  if (!bug) { quiz(); return card; }
  body.innerHTML = '<p>' + esc(t('errrev.fix_line')) + '</p><div class="err-ed"></div><p class="row err-actions"></p><div class="out" aria-live="polite"></div>';
  fetch(asset('course/' + S.lang + '/' + bug.file), FRESH).then((r) => (r.ok ? r.text() : Promise.reject(new Error('bug')))).then((src) => {
    const [start, tests] = splitTests(src);
    const out = $('.out', body);
    const check = async () => {
      if (over) return;
      out.textContent = t('checking_defi');
      try {
        const mine = splitTests(ed.value())[0];
        if (tamperReason(mine)) { out.textContent = t('site.server_tamper'); return; }
        const r = await execute(mine + '\n' + tests, true);
        if (testsPassed(r)) {
          out.innerHTML = '';
          $('.err-actions', body).remove();
          finish(true);
        } else {
          out.innerHTML = runOutputHtml(r);
        }
      } catch (err) {
        out.textContent = err.message;
      }
    };
    const ed = editor(start.replace(/^(\/\/[^\n]*\n)+\n?/, ''), check);
    $('textarea', ed).setAttribute('aria-label', t('comm.code_label'));
    $('.err-ed', body).appendChild(ed);
    const go = h('<button class="btn primary" type="button">' + esc(t('site.check')) + '</button>');
    const skip = h('<button class="btn" type="button">' + esc(t('errrev.give_up')) + '</button>');
    go.onclick = check;
    skip.onclick = () => { $('.err-actions', body).remove(); out.innerHTML = ''; finish(false); };
    $('.err-actions', body).append(go, skip);
  }).catch(quiz);
  return card;
}

function pageReview() {
  if (S.mode !== 'static') return pageHome();
  const due = dueReviews();
  const errs = errDue();
  const later = [...Object.values(reviews()), ...Object.values(errReviews())].map((x) => x.due).filter(Boolean).sort()[0];
  app.innerHTML = '<div class="container page">' + pageHead(t('review.title'), esc(t('review.lead'))) +
    (errs.length ? '<section class="err-review" aria-labelledby="er-h"><h2 id="er-h">' + esc(t('errrev.title')) + '</h2><p class="muted">' + esc(t('errrev.lead')) + '</p>' +
      '<div class="err-review-list" id="err-review"></div></section>' : '') +
    (due.length ? (errs.length ? '<h2 class="review-ex-h">' + esc(t('errrev.exercises')) + '</h2>' : '') + '<div class="review-list" id="review-list"></div>'
      : errs.length ? '' : '<div class="well review-empty"><p class="lead">' + esc(t('review.none')) + '</p>' + (later ? '<p class="muted">' + esc(t('review.later', { date: later })) + '</p>' : '') +
        '<p><a class="btn primary" href="#/bug">' + esc(t('bug.home_cta')) + '</a></p></div>') + '</div>';
  for (const code of errs) $('#err-review').appendChild(errCard(code));
  for (const e of due) {
    // on repart du code d'origine : le brouillon gardait la solution
    localStorage.removeItem('rouille.draft.' + (S.lang === 'fr' ? '' : S.lang + '.') + e.id);
    $('#review-list').appendChild(exerciseCard(e, due[0] === e));
  }
}

/**
 * Boss de chapitre : le chapitre fini, son exercice le plus coriace revient, sans indice ni solution, avec
 * trois vies. Chaque compilation ratée coûte un cœur ; la dernière lance le game over, et le boss se retente
 * le lendemain. Dans ce navigateur (rouille.boss).
 */
const BOSS_LIVES = 3;
function bossOf(ch) {
  const list = (ch.exercises || []).map((x) => (typeof x === 'string' ? allExercises().find((e) => e.id === x) : x))
    .filter((e) => e && e.kind !== 'step' && !/\/\d+_tests\//.test(e.file));
  if (!list.length || ch.kind === 'project') return null;
  return list.reduce((a, e) => ((e.difficulty || 1) >= (a.difficulty || 1) ? e : a), list[0]);
}
function bossState(id) {
  const all = local.get('boss', {});
  return (all && all[id]) || null;
}
function setBoss(id, st) {
  const all = local.get('boss', {});
  all[id] = st;
  local.set('boss', all);
}
function chapterDone(ch) {
  return (ch.exercises || []).length > 0 && ch.exercises.every((x) => isDone(typeof x === 'string' ? x : x.id));
}
/** L'encart du boss en bas d'un chapitre fini. */
function bossHtml(ch) {
  if (S.mode !== 'static' || !bossOf(ch) || !chapterDone(ch)) return '';
  const st = bossState(ch.id);
  const today = dayKey(new Date());
  const line = st && st.won ? t('boss.won_on', { date: st.won }) : st && st.lost === today ? t('boss.lost_today') : t('boss.ready');
  const can = !(st && st.won) && !(st && st.lost === today);
  return '<section class="well boss-card' + (st && st.won ? ' won' : '') + '"><div><h2>' + esc(t('boss.title', { title: ch.title })) + '</h2><p>' + esc(line) + '</p></div>' +
    (can ? '<a class="btn primary" href="#/boss/' + esc(ch.id) + '">' + esc(t('boss.go')) + '</a>' : '') + '</section>';
}

const HEART = '<svg viewBox="0 0 24 24" width="28" height="28" fill="currentColor" aria-hidden="true"><path d="M12 21s-7.5-4.6-9.6-9.2C.9 8.5 3 4.5 6.7 4.5c2.1 0 3.6 1.1 5.3 3 1.7-1.9 3.2-3 5.3-3 3.7 0 5.8 4 4.3 7.3C19.5 16.4 12 21 12 21z"/></svg>';

async function pageBoss(id) {
  const ch = S.course.chapters.find((c) => c.id === id);
  const e = ch && bossOf(ch);
  if (!e || S.mode !== 'static') return pageHome();
  const today = dayKey(new Date());
  const st = bossState(id);
  app.innerHTML = '<div class="container page" id="boss"><p><a class="btn small" href="#/c/' + esc(id) + '">' + esc(t('boss.back')) + '</a></p>' +
    pageHead(t('boss.title', { title: ch.title }), esc(t('boss.lead', { lives: BOSS_LIVES }))) + '<div id="boss-play"></div></div>';
  const play = $('#boss-play');
  if (!chapterDone(ch)) { play.innerHTML = '<p class="lead">' + esc(t('boss.locked')) + '</p>'; return; }
  if (st && (st.won || st.lost === today)) {
    play.innerHTML = '<div class="well boss-card' + (st.won ? ' won' : '') + '"><p class="lead">' + esc(st.won ? t('boss.won_on', { date: st.won }) : t('boss.lost_today')) + '</p></div>';
    return;
  }
  let src;
  try { src = await exerciseSource(e.file); } catch (err) { play.textContent = err.message; return; }
  if (!$('#boss')) return;
  const [code, tests] = splitTests(src);
  let lives = BOSS_LIVES;
  play.innerHTML = '<div class="defi-bar"><span class="boss-lives" id="lives" role="status"></span><span class="row" id="bossbar"></span></div>' +
    '<div class="split"><div id="bed"></div><div class="out" id="bout" aria-live="polite">' + esc(t('boss.help')) + '</div></div>';
  const livesEl = $('#lives');
  const drawLives = () => {
    livesEl.innerHTML = Array.from({ length: BOSS_LIVES }, (_, i) => '<span class="heart' + (i < lives ? '' : ' lost') + '">' + HEART + '</span>').join('') +
      '<span class="visually-hidden">' + esc(t('boss.lives', { n: lives, max: BOSS_LIVES })) + '</span>';
  };
  drawLives();
  const out = $('#bout');
  let busy = false;
  const fight = async () => {
    if (busy || lives <= 0) return;
    const mine = splitTests(ed.value())[0];
    const why = tamperReason(mine);
    if (why) { out.textContent = why; return; }
    busy = true;
    bFight.disabled = true;
    out.innerHTML = esc(t('bug.compiling'));
    try {
      const r = await execute(mine + '\n' + tests, true);
      if (r.status === 'success' && !/FAILED|panicked/.test(r.output) && /test result: ok\. [1-9]\d* passed/.test(r.output)) {
        setBoss(id, { won: today });
        confetti();
        sfx('win');
        sfx('level', 0.6);
        const days = new Set(local.get('days', []));
        days.add(today);
        local.set('days', [...days]);
        S.stats = staticStats();
        renderHeader();
        $('#bossbar').replaceChildren();
        out.classList.add('won');
        out.innerHTML = '<div class="defi-end"><h2>' + esc(t('boss.won')) + '</h2><p>' + esc(t('boss.won_line', { n: lives, max: BOSS_LIVES })) + '</p>' +
          '<div class="defi-end-actions"><a class="btn primary" href="#/c/' + esc(id) + '">' + esc(t('boss.back')) + '</a><a class="btn" href="#/parcours">' + esc(t('site.nav.path')) + '</a></div></div>';
        $('.defi-end-actions', out).appendChild(postcardButton(t('postcard.boss'), ch.title, t('boss.won_line', { n: lives, max: BOSS_LIVES })));
        return;
      }
      lives--;
      drawLives();
      out.innerHTML = runOutputHtml(r);
      if (lives <= 0) {
        setBoss(id, { lost: today });
        sfx('gameover');
        $('#bossbar').replaceChildren();
        out.insertAdjacentHTML('afterbegin', '<div class="result ko"><b>' + esc(t('boss.lost')) + '</b> ' + esc(t('boss.lost_today')) + '</div>');
      } else {
        sfx('ko');
      }
    } catch (err) {
      out.textContent = err.message; // réseau : pas de cœur perdu
    } finally {
      busy = false;
      bFight.disabled = false;
    }
  };
  const ed = editor(code, fight);
  $('#bed').appendChild(ed);
  if (tests) {
    $('#bed').appendChild(h('<details class="tests-ro"><summary>' + esc(t('site.tests_locked')) + '</summary><pre class="code"><code>' + highlight(tests) + '</code></pre></details>'));
  }
  const bFight = h('<button class="btn primary" type="button">' + esc(t('bug.compile')) + '</button>');
  bFight.onclick = fight;
  $('#bossbar').append(bFight);
  sfx('go');
}

/** Le rappel de Ferris (accueil, Bug du jour) : les révisions du jour. */
function reviewLineHtml() {
  if (S.mode !== 'static') return '';
  const n = dueReviews().length + errDue().length;
  return n ? '<p class="review-line"><a href="#/revision">' + esc(t('review.due', { n })) + '</a></p>' : '';
}

function staticExercise(e, el, body, actions, res, markDone) {
  const step = e.kind === 'step';
  // Les étapes d'un projet partagent le même fichier, donc le même brouillon.
  // Un brouillon par langue : le code (noms, textes, tests) est traduit.
  const draftKey = 'draft.' + (S.lang === 'fr' ? '' : S.lang + '.') + (step ? e.file : e.id);
  const locked = !/\/\d+_tests\//.test(e.file);
  let tests = '';
  let runTests = '';
  let original = null;
  let ed = null;
  let hintUsed = !!local.get('hint.' + e.id, false);
  const pre = $('pre.code', body);
  let mounting = null;
  const mount = () => (mounting ||= mountOnce().finally(() => { if (!ed) mounting = null; }));
  const mountOnce = async () => {
    if (ed) return;
    try {
      original = await exerciseSource(e.file);
      if (step) [tests, runTests] = await stepTests(e);
    } catch (err) {
      res.innerHTML = '<div class="result ko">' + esc(err.message) + '</div>';
      return;
    }
    if (ed) return;
    let draft = local.get(draftKey, null);
    if (locked && !step) {
      [original, tests] = splitTests(original);
      if (typeof draft === 'string') draft = splitTests(draft)[0];
    }
    ed = editor(typeof draft === 'string' ? draft : original, check);
    ed.addEventListener('input', () => local.set(draftKey, ed.value()));
    pre.replaceWith(ed);
    if (tests) {
      ed.insertAdjacentElement('afterend', h('<details class="tests-ro"><summary>' + esc(t('site.tests_locked')) + '</summary>' +
        '<pre class="code"><code>' + highlight(tests) + '</code></pre></details>'));
    }
    body.appendChild(h('<small class="muted">' + esc(t('site.online_saved')) + '</small>'));
  };
  const check = async () => {
    await mount();
    if (!ed) return;
    local.set(draftKey, ed.value());
    bCheck.disabled = true;
    bCheck.setAttribute('aria-busy', 'true');
    res.innerHTML = '<div class="result warn">' + esc(t('checking', { id: e.id })) + '</div>';
    try {
      const mine = locked ? splitTests(ed.value())[0] : ed.value();
      const why = locked ? tamperReason(mine) : '';
      if (why) throw new Error(why);
      const r = await execute(step ? mine + '\n' + runTests : locked ? mine + '\n' + tests : mine, true);
      if (r.status === 'success' && !/FAILED|panicked/.test(r.output) && /test result: ok\. [1-9]\d* passed/.test(r.output)) {
        res.innerHTML = '<div class="result ok"><b>' + esc(t('res.success', { id: e.id })) + '</b>' + coachHints(ed.value()) + '</div>';
        confetti();
        sfx('win');
        const resisted = !!local.get('missed.' + e.id, false) || hintUsed || !!local.get('solution.' + e.id, false);
        const gained = staticDone(e, hintUsed, !!local.get('solution.' + e.id, false));
        if (gained && resisted && e.kind !== 'step') scheduleReview(e.id);
        if (!gained) reviewPassed(e.id);
        localStorage.removeItem('rouille.missed.' + e.id);
        verifyOnServer({ action: 'check', kind: 'ex', id: e.id, code: mine, hint: hintUsed, solution: !!local.get('solution.' + e.id, false) })
          .then((v) => { if (v && v.valid === false) res.insertAdjacentHTML('beforeend', serverRefusedHtml(v.reason)); });
        markDone();
        if (gained) { rewards(gained, true); victory(e, gained); }
      } else {
        res.innerHTML = '<div class="out">' + runOutputHtml(r) + '</div>';
        sfx('ko');
        if (!isDone(e.id)) local.set('missed.' + e.id, true);
      }
    } catch (err) {
      res.innerHTML = '<div class="result ko">' + esc(err.message) + '</div>';
    }
    bCheck.disabled = false;
    bCheck.removeAttribute('aria-busy');
  };
  const bCheck = h('<button class="btn small primary" type="button">' + esc(t('site.check')) + '</button>');
  bCheck.onclick = check;
  const bHint = h('<button class="btn small" type="button">' + esc(t('site.hint')) + '</button>');
  bHint.onclick = () => {
    hintUsed = true;
    local.set('hint.' + e.id, true);
    res.innerHTML = '<div class="result warn">' + inline(e.hint || '') + '</div>';
  };
  const bReset = h('<button class="btn small" type="button">' + esc(t('site.reset')) + '</button>');
  bReset.onclick = async () => {
    await mount();
    if (!ed || !confirm(t('site.reset') + ' ?')) return;
    localStorage.removeItem('rouille.' + draftKey);
    ed.setValue(original);
    res.innerHTML = '';
  };
  const bSol = h('<button class="btn small" type="button">' + esc(t('site.solution')) + '</button>');
  bSol.onclick = async () => {
    if (!isDone(e.id) && !confirm(t('vs.solution_confirm'))) return;
    try {
      const [file, code] = await solutionSource(e.file);
      if (!isDone(e.id)) local.set('solution.' + e.id, true);
      res.innerHTML = '<div class="result warn"><b>' + esc(file) + '</b><pre class="code"><code>' + highlight(code) + '</code></pre></div>';
    } catch (err) {
      res.innerHTML = '<div class="result ko">' + esc(err.message) + '</div>';
    }
  };
  actions.append(bCheck, bHint, bSol, bReset);
  // Remplace l'aperçu par l'éditeur dès que la carte s'ouvre.
  $('.ex-head', el).addEventListener('click', () => {
    if (!el.classList.contains('open')) return;
    // Une autre étape a pu modifier le fichier commun entre-temps.
    const draft = local.get(draftKey, null);
    if (ed && step && typeof draft === 'string' && draft !== ed.value()) ed.setValue(draft);
    mount();
  });
  if (el.classList.contains('open')) mount();
}

/**
 * Carnet d'erreurs : chaque code d'erreur du compilateur rencontré (E0382…) y est « capturé », avec la date de
 * la première rencontre et le nombre de fois. Une erreur devient une prise, pas un échec. Dans ce navigateur.
 */
function notebook() {
  const c = local.get('carnet', {});
  return c && typeof c === 'object' && !Array.isArray(c) ? c : {};
}
function capture(codes) {
  const c = notebook();
  const fresh = [];
  for (const code of new Set(codes)) {
    if (!/^E\d{4}$/.test(code || '')) continue;
    if (!c[code]) { c[code] = { first: dayKey(new Date()), n: 0 }; fresh.push(code); }
    c[code].n = (c[code].n || 0) + 1;
  }
  if (!codes.length) return;
  local.set('carnet', c);
  if (fresh.length) {
    const r = errReviews();
    fresh.forEach((k) => { if (!r[k]) r[k] = { step: 0, due: inDays(1) }; });
    local.set('err_review', r);
  }
  fresh.forEach((code, i) => {
    const e = S.errors[code];
    setTimeout(() => {
      toast('<b>' + esc(t('carnet.caught', { code })) + '</b> <span class="rarity rarity-' + rarityOf(code) + '">' + esc(t('rarity.' + rarityOf(code))) + '</span>' + (e ? '<br><small>' + esc(e.title) + '</small>' : '') +
        '<br><a href="#/erreurs">' + esc(t('carnet.see')) + '</a>', 6000);
      sfx('badge');
    }, 600 + i * 400);
  });
}

function explainHtml(code, e) {
  if (!e) return '';
  return '<div class="explain"><b>[' + esc(code) + '] ' + esc(e.title) + '</b><br>' + esc(e.explain) + (e.fix ? '<br>' + esc(e.fix) : '') + '</div>';
}

function resultHtml(r) {
  const diags = (r.diagnostics || []).filter((d) => d.severity === 'error' && d.code !== 'test');
  capture(diags.map((d) => d.code));
  if (r.status === 'success') {
    let html = '<div class="result ok"><b>' + esc(t('res.success', { id: r.id })) + '</b>';
    for (const a of r.advice || []) html += '<pre>' + esc(a.rendered) + '</pre>' + explainHtml(a.code, a.explanation);
    return html + '</div>';
  }
  if (r.status === 'test_failed') {
    return '<div class="result warn"><b>' + esc(t('res.test_failed', { id: r.id })) + '</b>' +
      (r.failed_tests || []).map((f) => '<pre>' + esc(f.name) + '\n' + esc(f.message) + '</pre>').join('') + '</div>';
  }
  if (r.status === 'timeout') return '<div class="result ko">' + esc(t('res.timeout')) + '</div>';
  return '<div class="result ko"><b>' + esc(t('res.compile_error', { id: r.id })) + '</b>' +
    diags.map((d) => '<pre>' + esc(d.rendered || d.message) + '</pre>' + explainHtml(d.code, d.explanation)).join('') +
    (diags.length ? '' : '<pre>' + esc(r.tests_output || r.output || '') + '</pre>') + '</div>';
}

// ------------------------------------------------------------------ quiz

function quizBox(ch) {
  const qs = ch.quiz;
  const box = h('<section class="well quiz" aria-live="polite"></section>');
  let i = 0;
  let score = 0;
  const show = () => {
    if (i >= qs.length) {
      // Fin du quiz : le score en grand, les étoiles, un mot, et la suite.
      const total = qs.length;
      const perfect = score === total;
      const stars = perfect ? 3 : score / total >= 0.6 ? 2 : score ? 1 : 0;
      const next = S.course.chapters[S.course.chapters.indexOf(ch) + 1];
      const nextBtn = next ? '<a class="btn' + (perfect ? ' primary' : '') + '" href="#/c/' + esc(next.id) + '">' + esc(t('site.next')) + '</a>' : '';
      const retry = '<button class="btn' + (perfect ? '' : ' primary') + '" type="button" data-retry>' + esc(t('site.retry')) + '</button>';
      box.innerHTML = '<div class="quiz-end' + (perfect ? ' perfect' : '') + '">' +
        '<p class="qe-score" aria-label="' + esc(t('quiz.score', { score, total })) + '"><span class="figure">' + score + '</span><span class="qe-total">/' + total + '</span></p>' +
        '<div class="qe-text">' + starsHtml(stars, 'qe-stars') +
        '<p class="qe-msg">' + esc(t(perfect ? 'site.quiz_end_perfect' : stars >= 2 ? 'site.quiz_end_good' : 'site.quiz_end_low')) + '</p>' +
        '<p class="qe-xp" hidden></p>' +
        '<div class="qe-actions">' + (perfect ? nextBtn + retry : retry + nextBtn) + '</div></div></div>';
      $('[data-retry]', box).onclick = () => { i = 0; score = 0; show(); };
      const xpLine = (n) => { if (n > 0) { const el = $('.qe-xp', box); el.textContent = t('site.quiz_end_xp', { n }); el.hidden = false; } };
      if (perfect) confetti();
      sfx(perfect ? 'win' : stars >= 2 ? 'coin' : 'tap');
      if (S.mode === 'local') {
        post('/api/quiz/' + encodeURIComponent(ch.id), { score, total: qs.length }).then((r) => { xpLine(r && r.xp_gained); rewards(r); }).catch(() => {});
      } else {
        const prev = S.stats || staticStats(true);
        const best = local.get('quiz', {});
        const gained = Math.max(0, score - (best[ch.id] || 0)) * 5;
        best[ch.id] = Math.max(best[ch.id] || 0, score);
        local.set('quiz', best);
        if (gained > 0) {
          const days = new Set(local.get('days', []));
          days.add(dayKey(new Date()));
          local.set('days', [...days]);
        }
        S.stats = staticStats();
        xpLine(gained);
        rewards({ xp_gained: gained, level_up: S.stats.level > prev.level, stats: S.stats, new_badges: newBadges(prev, S.stats) });
      }
      return;
    }
    const q = qs[i];
    let right = null;
    box.innerHTML = '<h3>' + esc(t('site.quiz')) + ' <small>' + (i + 1) + '/' + qs.length + '</small></h3><div class="q">' + inline(q.q) + '</div>' +
      (q.code ? '<pre class="code"><code>' + highlight(q.code) + '</code></pre>' : '');
    // Les réponses dans un ordre différent à chaque fois : on retient la bonne, pas sa place.
    shuffled(q.choices.map((_, j) => j)).forEach((j) => {
      const c = q.choices[j];
      const b = h('<button class="choice" type="button">' + inline(c) + '</button>');
      b.onclick = () => {
        box.querySelectorAll('.choice').forEach((x) => { x.disabled = true; });
        if (right) right.classList.add('right');
        if (j === q.answer) { score++; sfx('right'); }
        else { b.classList.add('wrong'); sfx('wrong'); }
        if (q.explain) box.appendChild(h('<div class="why">' + inline(q.explain) + '</div>'));
        const nx = h('<button class="btn primary" type="button">' + esc(i + 1 < qs.length ? t('site.next_q') : t('site.finish')) + '</button>');
        nx.onclick = () => { i++; show(); };
        box.appendChild(nx);
        nx.focus();
      };
      if (j === q.answer) right = b;
      box.appendChild(b);
    });
  };
  show();
  return box;
}

/** Une copie mélangée (Fisher-Yates). */
function shuffled(list) {
  const a = list.slice();
  for (let i = a.length - 1; i > 0; i--) {
    const k = Math.floor(Math.random() * (i + 1));
    [a[i], a[k]] = [a[k], a[i]];
  }
  return a;
}

// ------------------------------------------------------------------ éditeur de code

// ------------------------------------------------------------------ éditeur : comme dans VS Code
const IND = '    ';
const PAIRS = { '(': ')', '[': ']', '{': '}', '"': '"' };
const CLOSERS = new Set([')', ']', '}', '"']);

/** Remplace [a, b) par `text` en gardant l'historique d'annulation (Ctrl+Z), puis place la sélection. */
function edit(ta, a, b, text, selA, selB = selA) {
  ta.focus();
  ta.setSelectionRange(a, b);
  const ok = text ? document.execCommand('insertText', false, text) : document.execCommand('delete');
  if (!ok) {
    ta.setRangeText(text, a, b, 'end');
    ta.dispatchEvent(new Event('input'));
  }
  ta.setSelectionRange(selA, selB);
}

/** Les lignes touchées par la sélection : [début de la première, fin de la dernière]. */
function lineSpan(v, a, b) {
  const start = v.lastIndexOf('\n', a - 1) + 1;
  let end = v.indexOf('\n', b > a && v[b - 1] === '\n' ? b - 1 : b);
  if (end < 0) end = v.length;
  return [start, end];
}

/** Applique `fn` à chaque ligne de la sélection et garde la sélection sur ces lignes. */
function mapLines(ta, fn) {
  const v = ta.value;
  const [a, b] = lineSpan(v, ta.selectionStart, ta.selectionEnd);
  const lines = v.slice(a, b).split('\n');
  const out = fn(lines).join('\n');
  const single = ta.selectionStart === ta.selectionEnd;
  const shift = out.split('\n')[0].length - lines[0].length;
  const caret = Math.max(a, ta.selectionStart + shift);
  edit(ta, a, b, out, single ? caret : a, single ? caret : a + out.length);
}

/** Est-on dans une chaîne ou un commentaire, sur cette ligne, avant `pos` ? */
function inStringOrComment(v, pos) {
  const line = v.slice(v.lastIndexOf('\n', pos - 1) + 1, pos);
  let str = false;
  for (let i = 0; i < line.length; i++) {
    if (!str && line[i] === '/' && line[i + 1] === '/') return true;
    if (line[i] === '\\') { i++; continue; }
    if (line[i] === '"') str = !str;
  }
  return str;
}

function editKey(ta, e, onRun) {
  const v = ta.value;
  const a = ta.selectionStart;
  const b = ta.selectionEnd;
  const before = v[a - 1] || '';
  const after = v[b] || '';
  const mod = e.ctrlKey || e.metaKey;
  // Échap puis Tab : on sort de l'éditeur (Tab ne doit pas piéger le clavier).
  if (e.key === 'Escape') { ta.dataset.tabOut = '1'; return; }
  if (e.key !== 'Tab' && e.key !== 'Shift') delete ta.dataset.tabOut;

  if (e.key === 'Enter' && mod) {
    e.preventDefault();
    onRun && onRun();
  } else if (mod && (e.key === '/' || e.code === 'Slash')) {
    // Ctrl+/ : commente ou décommente les lignes
    e.preventDefault();
    mapLines(ta, (lines) => {
      const used = lines.filter((l) => l.trim());
      const off = used.length && used.every((l) => /^\s*\/\//.test(l));
      const pad = Math.min(...used.map((l) => l.match(/^ */)[0].length));
      return lines.map((l) => !l.trim() ? l : off ? l.replace(/^(\s*)\/\/ ?/, '$1') : l.slice(0, pad) + '// ' + l.slice(pad));
    });
  } else if (e.key === 'Tab' && !mod && !e.altKey) {
    if (ta.dataset.tabOut) { delete ta.dataset.tabOut; return; }
    e.preventDefault();
    if (e.shiftKey) mapLines(ta, (lines) => lines.map((l) => l.replace(/^ {1,4}/, '')));
    else if (a !== b && v.slice(a, b).includes('\n')) mapLines(ta, (lines) => lines.map((l) => (l ? IND + l : l)));
    else {
      const col = a - (v.lastIndexOf('\n', a - 1) + 1);
      const pad = ' '.repeat(4 - (col % 4));
      edit(ta, a, b, pad, a + pad.length);
    }
  } else if (e.key === 'Enter' && !e.shiftKey && !e.altKey) {
    e.preventDefault();
    const lineStart = v.lastIndexOf('\n', a - 1) + 1;
    const indent = v.slice(lineStart, a).match(/^ */)[0];
    const last = v.slice(lineStart, a).trimEnd().slice(-1);
    const opens = last !== '' && '{[('.includes(last);
    if (opens && after === PAIRS[last]) {
      // Entrée entre { et } : bloc ouvert, curseur sur la ligne du milieu
      const text = '\n' + indent + IND + '\n' + indent;
      edit(ta, a, b, text, a + 1 + indent.length + IND.length);
    } else {
      const text = '\n' + indent + (opens ? IND : '');
      edit(ta, a, b, text, a + text.length);
    }
  } else if (e.key === 'Backspace' && !mod && a === b && a > 0) {
    if (PAIRS[before] && PAIRS[before] === after) {
      // efface la paire vide d'un coup : (|) → |
      e.preventDefault();
      edit(ta, a - 1, a + 1, '', a - 1);
    } else {
      const lineStart = v.lastIndexOf('\n', a - 1) + 1;
      const head = v.slice(lineStart, a);
      if (head.length && /^ +$/.test(head)) {
        // dans l'indentation : recule d'un niveau entier
        e.preventDefault();
        const n = head.length % 4 || 4;
        edit(ta, a - n, a, '', a - n);
      }
    }
  } else if (!mod && !e.altKey && e.key.length === 1) {
    const k = e.key;
    if (CLOSERS.has(k) && a === b && after === k && (k !== '"' || (inStringOrComment(v, a) && before !== '\\'))) {
      // on tape le caractère fermant déjà là : on passe dessus
      e.preventDefault();
      ta.setSelectionRange(a + 1, a + 1);
      return;
    }
    if (PAIRS[k]) {
      if (a !== b) {
        // une sélection : on l'entoure
        e.preventDefault();
        edit(ta, a, b, k + v.slice(a, b) + PAIRS[k], a + 1, b + 1);
        return;
      }
      const comment = inStringOrComment(v, a);
      const free = !after || /[\s)\]};,.]/.test(after);
      const quoteOk = k !== '"' || (!/[\w"\\]/.test(before) && !comment);
      if (free && quoteOk && (k === '"' || !comment)) {
        e.preventDefault();
        edit(ta, a, b, k + PAIRS[k], a + 1);
        return;
      }
    }
    if (k === '}' && a === b) {
      // } seul sur sa ligne : on le ramène au niveau du bloc
      const lineStart = v.lastIndexOf('\n', a - 1) + 1;
      const head = v.slice(lineStart, a);
      if (head.length >= 4 && /^ +$/.test(head)) {
        e.preventDefault();
        const n = head.length % 4 || 4;
        edit(ta, a - n, a, '}', a - n + 1);
      }
    }
  }
}

// ------------------------------------------------------------------ éditeur : autocomplétion (Ctrl+Espace)
const AC_MACROS = 'println print eprintln format vec assert assert_eq assert_ne panic todo unimplemented matches write writeln dbg'.split(' ');
const AC_METHODS = ('len is_empty push pop insert remove get get_mut contains iter iter_mut into_iter map filter filter_map collect sum product count ' +
  'enumerate zip rev skip take chain flat_map fold any all max min max_by_key min_by_key position find last first nth peekable ' +
  'unwrap unwrap_or unwrap_or_else unwrap_or_default expect is_some is_none is_ok is_err ok ok_or map_err and_then ' +
  'clone to_string to_owned as_str chars bytes lines split split_whitespace splitn trim parse starts_with ends_with replace ' +
  'to_uppercase to_lowercase push_str join entry or_insert or_default keys values sort sort_by sort_by_key dedup retain extend ' +
  'borrow borrow_mut lock send recv abs pow sqrt min max cmp then').split(' ');
const AC_PATHS = 'new from default with_capacity clone spawn channel scope'.split(' ');

/** Les suggestions pour le mot en cours : mots-clés, types, macros, méthodes après « . », noms déjà présents dans le code. */
function acItems(v, pos) {
  const head = v.slice(0, pos);
  const word = (head.match(/[A-Za-z_]\w*$/) || [''])[0];
  const lead = head.slice(0, head.length - word.length);
  const kind = /\.$/.test(lead) ? 'method' : /::$/.test(lead) ? 'path' : 'any';
  const seen = new Set();
  const items = [];
  const add = (label, k, insert) => {
    if (seen.has(label) || label === word) return;
    seen.add(label);
    items.push({ label, kind: k, insert: insert || label });
  };
  const names = [...new Set(v.match(/\b[A-Za-z_]\w{2,}\b/g) || [])];
  const own = names.filter((n) => !KW.has(n) && !TY.has(n));
  if (kind === 'method') {
    AC_METHODS.forEach((m) => add(m, 'method', m + '($)'));
    own.filter((n) => /^[a-z_]/.test(n)).forEach((n) => add(n, 'name'));
  } else if (kind === 'path') {
    AC_PATHS.forEach((m) => add(m, 'method', m + '($)'));
    own.forEach((n) => add(n, 'name'));
  } else {
    names.forEach((n) => add(n, KW.has(n) ? 'keyword' : TY.has(n) ? 'type' : 'name'));
    [...KW].forEach((k) => add(k, 'keyword'));
    [...TY].forEach((k) => add(k, 'type'));
    AC_MACROS.forEach((m) => add(m + '!', 'macro', m === 'vec' ? 'vec![$]' : m === 'matches' ? 'matches!($)' : m + '!($)'));
  }
  const w = word.toLowerCase();
  const fuzzy = (label) => {
    let i = 0;
    for (const c of label.toLowerCase()) if (c === w[i]) i++;
    return i === w.length;
  };
  const score = (it) => (it.label.startsWith(word) ? 0 : it.label.toLowerCase().startsWith(w) ? 1 : 2) * 10 + ((it.kind === 'name') === (kind === 'any') ? 0 : 1);
  return {
    word,
    items: items.filter((it) => !word || fuzzy(it.label)).sort((x, y) => score(x) - score(y) || (word ? x.label.length - y.label.length || x.label.localeCompare(y.label) : 0)).slice(0, 8),
  };
}

/** Branche la liste de suggestions sur un éditeur. */
function autocomplete(el, ta) {
  const list = h('<ul class="ac" role="listbox" id="ac-' + Math.random().toString(36).slice(2, 8) + '" hidden></ul>');
  el.appendChild(list);
  ta.setAttribute('aria-autocomplete', 'list');
  ta.setAttribute('aria-controls', list.id);
  let state = null;
  let mute = false;
  const close = () => {
    state = null;
    list.hidden = true;
    ta.removeAttribute('aria-activedescendant');
    ta.setAttribute('aria-expanded', 'false');
  };
  const caretXY = () => {
    const cs = getComputedStyle(ta);
    const before = ta.value.slice(0, ta.selectionStart).split('\n');
    const probe = document.createElement('span');
    probe.textContent = 'MMMMMMMMMM';
    probe.style.cssText = 'position:absolute;visibility:hidden;white-space:pre;font:' + cs.font;
    el.appendChild(probe);
    const cw = probe.getBoundingClientRect().width / 10;
    probe.remove();
    const lh = parseFloat(cs.lineHeight) || 20;
    return {
      x: parseFloat(cs.paddingLeft) + before[before.length - 1].length * cw - ta.scrollLeft,
      y: parseFloat(cs.paddingTop) + (before.length - 1) * lh - ta.scrollTop,
      lh,
    };
  };
  const render = () => {
    list.innerHTML = state.items.map((it, i) => '<li role="option" id="' + list.id + '-' + i + '"' + (i === state.at ? ' aria-selected="true"' : '') + '>' +
      '<span class="ac-label">' + esc(it.label) + '</span><span class="ac-kind">' + esc(t('site.ac.' + it.kind)) + '</span></li>').join('');
    ta.setAttribute('aria-activedescendant', list.id + '-' + state.at);
    const sel = list.children[state.at];
    if (sel) sel.scrollIntoView({ block: 'nearest' });
  };
  const open = (force) => {
    const pos = ta.selectionStart;
    if (pos !== ta.selectionEnd || inStringOrComment(ta.value, pos)) return close();
    const r = acItems(ta.value, pos);
    const trigger = /(\.|::)$/.test(ta.value.slice(0, pos - r.word.length));
    if (!r.items.length || (!force && r.word.length < 2 && !trigger)) return close();
    state = { items: r.items, at: 0, word: r.word };
    list.hidden = false;
    ta.setAttribute('aria-expanded', 'true');
    render();
    const { x, y, lh } = caretXY();
    const below = y + lh + list.offsetHeight < el.clientHeight;
    list.style.left = Math.max(4, Math.min(x, el.clientWidth - list.offsetWidth - 4)) + 'px';
    list.style.top = (below ? y + lh + 4 : Math.max(4, y - list.offsetHeight - 4)) + 'px';
  };
  const accept = () => {
    const it = state.items[state.at];
    const pos = ta.selectionStart;
    const start = pos - state.word.length;
    let text = it.insert;
    let caret = text.indexOf('$');
    text = text.replace('$', '');
    // pas de parenthèses en double si elles sont déjà là
    if (caret >= 0 && ta.value[pos] === '(' && text.endsWith('()')) { text = text.slice(0, -2); caret = -1; }
    close();
    mute = true;
    edit(ta, start, pos, text, start + (caret >= 0 ? caret : text.length));
  };
  ta.addEventListener('keydown', (e) => {
    if ((e.ctrlKey || e.metaKey) && (e.key === ' ' || e.code === 'Space')) {
      e.preventDefault();
      e.stopImmediatePropagation();
      open(true);
      return;
    }
    if (!state) return;
    const n = state.items.length;
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      state.at = (state.at + (e.key === 'ArrowDown' ? 1 : n - 1)) % n;
      render();
    } else if ((e.key === 'Enter' && !e.ctrlKey && !e.metaKey && !e.shiftKey) || e.key === 'Tab') {
      e.preventDefault();
      accept();
    } else if (e.key === 'Escape') {
      e.preventDefault();
      close();
    } else return;
    e.stopImmediatePropagation();
  });
  ta.addEventListener('input', (e) => {
    if (mute) { mute = false; return; }
    const typed = e.inputType === 'insertText' && /[\w.:]/.test(e.data || '');
    if (typed || (state && /^delete/.test(e.inputType || ''))) open(!!state);
    else close();
  });
  ta.addEventListener('blur', close);
  ta.addEventListener('click', close);
  ta.addEventListener('scroll', () => state && open(true));
  list.addEventListener('mousedown', (e) => {
    const li = e.target.closest('li');
    if (!li) return;
    e.preventDefault();
    state.at = [...list.children].indexOf(li);
    accept();
  });
}

function editor(initial, onRun) {
  const el = h('<div class="editor"><pre aria-hidden="true"></pre><textarea spellcheck="false" autocapitalize="off" autocomplete="off"></textarea></div>');
  const ta = $('textarea', el);
  const pre = $('pre', el);
  const sync = () => {
    pre.innerHTML = highlight(ta.value) + '\n';
    pre.scrollTop = ta.scrollTop;
    pre.scrollLeft = ta.scrollLeft;
  };
  ta.value = initial;
  ta.addEventListener('input', sync);
  ta.addEventListener('scroll', () => { pre.scrollTop = ta.scrollTop; pre.scrollLeft = ta.scrollLeft; });
  autocomplete(el, ta);
  ta.addEventListener('keydown', (e) => editKey(ta, e, onRun));
  sync();
  el.value = () => ta.value;
  el.setValue = (v) => { ta.value = v; sync(); };
  return el;
}

/** Conseils du coach (mêmes règles que l'extension VS Code). */
function coachHints(code) {
  const out = [];
  const masked = code.replace(/\/\/[^\n]*/g, (m) => ' '.repeat(m.length)).replace(/"(?:\\.|[^"\\])*"/g, (m) => '"' + ' '.repeat(m.length - 2) + '"');
  for (const rule of S.lints) {
    let re;
    try { re = new RegExp(rule.pattern, 'gm'); } catch (_) { continue; }
    const m = re.exec(masked);
    if (m) {
      const line = masked.slice(0, m.index).split('\n').length;
      out.push('<div class="coach">L' + line + ' : ' + esc(rule.message) + '</div>');
    }
  }
  return out.join('');
}

/** Exécute du code : localement via la CLI, sinon via le Playground Rust officiel. */
async function execute(code, test) {
  if (S.mode === 'local') return post('/api/run', { code, mode: test ? 'test' : 'run' });
  // le Playground officiel compile en ligne : s'il ne répond pas, une seconde tentative, puis un message clair
  const ask = () => getJSON('https://play.rust-lang.org/execute', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ channel: 'stable', mode: 'debug', edition: '2024', crateType: 'bin', tests: !!test, code, backtrace: false }),
    signal: AbortSignal.timeout ? AbortSignal.timeout(45000) : undefined,
  });
  let r;
  try {
    r = await ask();
  } catch (_) {
    await new Promise((ok) => setTimeout(ok, 1500));
    try { r = await ask(); } catch (_) { throw new Error(t('site.playground_down')); }
  }
  const codes = [...new Set((r.stderr.match(/error\[(E\d{4})\]/g) || []).map((x) => x.slice(6, 11)))];
  return {
    status: r.success ? 'success' : /error(\[E\d+\])?:/.test(r.stderr) && !/Running/.test(r.stderr) ? 'compile_error' : test && /test result: FAILED/.test(r.stdout) ? 'test_failed' : 'runtime_error',
    output: r.stdout + (r.stderr ? '\n' + r.stderr : ''),
    diagnostics: codes.map((c) => ({ severity: 'error', code: c, message: '', rendered: '', explanation: S.errors[c] })),
  };
}

function runOutputHtml(r) {
  const diags = (r.diagnostics || []).filter((d) => d.severity === 'error');
  let html = '';
  for (const d of diags) {
    if (d.rendered) html += esc(d.rendered) + '\n';
    html += explainHtml(d.code, d.explanation);
  }
  capture(diags.map((d) => d.code));
  if (r.output) html += esc(r.output);
  const head = { success: 'OK', compile_error: t('site.compile_error'), test_failed: t('site.tests_failed'), runtime_error: t('site.runtime_error'), timeout: t('res.timeout') }[r.status] || r.status;
  return '<b>' + esc(head) + '</b>\n\n' + (html || '');
}

// ------------------------------------------------------------------ playground

const PLAYGROUND_DEFAULT = `// Bac à sable : écris du Rust, Ctrl+Entrée pour exécuter.
fn main() {
    let langages = vec!["Rust", "Rouille", "🦀"];
    for (i, nom) in langages.iter().enumerate() {
        println!("{i}: Bonjour {nom} !");
    }
}
`;

function pagePlayground() {
  const saved = local.get('playground', PLAYGROUND_DEFAULT);
  app.innerHTML = '<div class="container page">' + pageHead(t('site.nav.playground'), esc(S.mode === 'local' ? t('site.pg_local') : t('site.pg_remote'))) +
    '<div class="toolbar" id="pgbar"></div><div class="split"><div id="pged"></div><div><div class="out" id="pgout" aria-live="polite" data-empty="' + esc(t('site.out_empty')) + '"></div><div id="pgcoach"></div></div></div></div>';
  const out = $('#pgout');
  const run = async (test) => {
    local.set('playground', ed.value());
    out.innerHTML = esc(t('site.compiling'));
    $('#pgcoach').innerHTML = coachHints(ed.value());
    try {
      out.innerHTML = runOutputHtml(await execute(ed.value(), test));
    } catch (e) {
      out.textContent = e.message;
    }
  };
  const ed = editor(saved, () => run(false));
  $('#pged').appendChild(ed);
  const bRun = h('<button class="btn primary" type="button">' + esc(t('site.run')) + '</button>');
  bRun.onclick = () => run(false);
  const bTest = h('<button class="btn" type="button">' + esc(t('site.test')) + '</button>');
  bTest.onclick = () => run(true);
  const bReset = h('<button class="btn" type="button">' + esc(t('site.reset')) + '</button>');
  bReset.onclick = () => ed.setValue(PLAYGROUND_DEFAULT);
  $('#pgbar').append(bRun, bTest, bReset);
  $('#pgcoach').innerHTML = coachHints(saved);
}

// ------------------------------------------------------------------ défis

function defiBest(id) {
  if (S.mode === 'local') {
    const d = S.stats && S.stats.progress && S.stats.progress.defis && S.stats.progress.defis[id];
    return d ? d.best : undefined;
  }
  return local.get('defis', {})[id];
}

function pageDefis() {
  const g = golfToday();
  const golf = g ? '<a class="well golf-card" href="#/golf"><span><b>' + esc(t('golf.heading', { n: g.week, title: g.defi.title })) + '</b><small>' + esc(t('golf.rule.' + g.rule)) + '</small></span>' +
    '<span class="btn small">' + esc(t('golf.cta')) + '</span></a>' : '';
  app.innerHTML = '<div class="container page">' + pageHead(t('defi.title'), esc(t('site.defis_lead'))) + staticBanner() + golf +
    '<a class="well golf-card comm-card" href="#/communaute"><span><b>' + esc(t('comm.title')) + '</b><small>' + esc(t('comm.card')) + '</small></span>' +
    '<span class="btn small">' + esc(t('comm.cta')) + '</span></a>' +
    (accountEnabled() ? '<a class="well golf-card comm-card" href="#/duel"><span><b>' + esc(t('duel.title')) + '</b><small>' + esc(t('duel.card')) + '</small></span>' +
      '<span class="btn small">' + esc(t('duel.card_cta')) + '</span></a>' : '') +
    '<ol class="menu defis">' + (S.course.defis || []).map((d) => {
      const best = defiBest(d.id);
      return '<li><a class="item" href="#/defi/' + esc(d.id) + '"><span class="num">' + fmtTime(d.time) + '</span>' +
        '<span class="t"><h3>' + esc(d.title) + '</h3><p>' + esc(d.description) + '</p></span>' +
        '<span class="meta">' + (best !== undefined ? esc(t('site.best', { time: local.get('defis_ms', {})[d.id] !== undefined ? fmtMs(local.get('defis_ms', {})[d.id]) : fmtTime(best) })) : esc(t('site.difficulty', { n: d.difficulty }))) + '</span></a></li>';
    }).join('') + '</ol></div>';
}

/** Énoncé d'un défi : les commentaires en tête du fichier (sans la ligne de titre), en Markdown. */
function defiBrief(src) {
  const out = [];
  for (const line of String(src || '').replace(/\r/g, '').split('\n')) {
    if (!line.startsWith('//')) break;
    out.push(line.replace(/^\/\/ ?/, ''));
  }
  if (out.length && /^⏱/.test(out[0])) out.shift();
  return out.join('\n').trim();
}

/**
 * Le fantôme d'un défi : le temps d'un ami (lien #/defi/<id>/<ms>/<pseudo>), sinon celui du n°1 du classement
 * (temps vérifié par le serveur), sinon ton meilleur temps sur ce navigateur (ou exprès : #/defi/<id>/moi).
 * Pendant la partie, sa barre avance à son rythme : il « arrive » à son temps.
 */
function defiGhost(id, ms, name, rec) {
  const n = Number(ms);
  if (Number.isInteger(n) && n >= 1000 && n <= 3600000) {
    const who = PSEUDO.test(decodeURIComponent(name || '')) ? decodeURIComponent(name) : '';
    return { ms: n, name: who || t('ghost.friend'), friend: true };
  }
  if (rec && ms !== 'moi' && !rec.moi && rec.ms >= 1000 && rec.ms <= 3600000 && PSEUDO.test(rec.pseudo || '')) {
    return { ms: rec.ms, name: rec.pseudo, record: true };
  }
  const mine = local.get('defis_ms', {})[id];
  return Number.isFinite(mine) ? { ms: mine, name: t('ghost.you'), friend: false } : null;
}

/** Les records des défis (le n°1 de chacun, parmi les inscrits au classement), gardés cinq minutes. */
let defiRecords = { at: 0, map: null };
async function defiRecord(id) {
  if (!accountEnabled() || !Account.sb) return null;
  if (!defiRecords.map || Date.now() - defiRecords.at > 300000) {
    try {
      const call = Account.sb.rpc('defi_records');
      const { data, error } = await Promise.race([call, new Promise((r) => setTimeout(() => r({ data: null, error: 'lent' }), 2500))]);
      if (error || !Array.isArray(data)) return null;
      defiRecords = { at: Date.now(), map: Object.fromEntries(data.map((r) => [r.defi, r])) };
    } catch (_) {
      return null;
    }
  }
  return defiRecords.map[id] || null;
}

/** Lien « je t'ai battu » : le même défi, avec ton temps comme fantôme. */
async function challengeFriend(d, ms) {
  const base = (window.ROUILLE_CONFIG && window.ROUILLE_CONFIG.siteUrl) || location.href.split('#')[0];
  const url = base + '#/defi/' + encodeURIComponent(d.id) + '/' + Math.round(ms) + (Account.pseudo ? '/' + encodeURIComponent(Account.pseudo) : '');
  const text = t('ghost.share_text', { title: d.title, time: fmtMs(ms) });
  return shareText(text, url, t('ghost.copied'));
}

async function pageDefi(id, ghostMs, ghostName) {
  const d = (S.course.defis || []).find((x) => x.id === id);
  if (!d) return pageDefis();
  const rec = ghostMs && ghostMs !== 'moi' ? null : await defiRecord(id);
  const ghost = defiGhost(id, ghostMs, ghostName, rec);
  const mine = local.get('defis_ms', {})[id];
  const intro = !ghost ? '' : ghost.record ? t('ghost.record', { name: ghost.name, time: fmtMs(ghost.ms) })
    : ghost.friend ? t('ghost.challenged', { name: ghost.name, time: fmtMs(ghost.ms) })
    : rec && rec.moi ? t('ghost.yours_first', { time: fmtMs(ghost.ms) }) : t('ghost.yours', { time: fmtMs(ghost.ms) });
  app.innerHTML = '<div class="container page" id="defi"><p><a class="btn small" href="#/defis">' + esc(t('site.all_defis')) + '</a></p>' +
    '<div class="page-head" style="margin-top:var(--space-xl)"><h1 class="h-page">' + esc(d.title) + '</h1><p class="lead">' + esc(d.description) + '</p></div>' +
    '<div class="well brief lesson" id="brief"></div>' +
    '<div class="well intro" id="intro"><div><span class="figure">' + fmtTime(d.time) + '</span><br><small class="muted">' + esc(t('site.time')) + ', ' + esc(t('site.difficulty', { n: d.difficulty })) + '</small></div>' +
    '<p>' + esc(t('site.defi_ready')) + '</p>' +
    (ghost ? '<p class="ghost-intro">' + esc(intro) + (ghost.record && Number.isFinite(mine) ? ' <a href="#/defi/' + encodeURIComponent(id) + '/moi">' + esc(t('ghost.mine_instead')) + '</a>' : '') + '</p>' : '') +
    '</div></div>';
  fetch(asset('course/' + S.lang + '/' + d.file), FRESH).then((r) => (r.ok ? r.text() : '')).then((src) => {
    const box = $('#brief');
    if (!box) return;
    const md = defiBrief(src);
    if (md) box.innerHTML = markdown(md);
    else box.remove();
  }).catch(() => { const box = $('#brief'); if (box) box.remove(); });
  const go = h('<button class="btn primary" type="button">' + esc(t('site.defi_go')) + '</button>');
  $('#intro').appendChild(h('<div></div>')).appendChild(go);
  go.onclick = async () => {
    let code;
    let start;
    try {
      if (S.mode === 'local') {
        const r = await post('/api/defi/start/' + encodeURIComponent(id));
        code = r.code;
        start = r.start * 1000;
      } else {
        code = await (await fetch(asset('course/' + S.lang + '/' + d.file), FRESH)).text();
        start = Date.now();
        verifyOnServer({ action: 'start', kind: 'defi', id });
      }
    } catch (e) {
      return toast(esc(e.message));
    }
    $('#intro').remove();
    sfx('go');
    // En ligne, les tests du défi ne sont pas modifiables (comme pour les exercices).
    let tests = '';
    if (S.mode !== 'local') [code, tests] = splitTests(code);
    const area = h('<div><div class="defi-bar"><span class="timer" id="timer" role="timer"></span>' +
      (ghost ? '<span class="ghost" aria-hidden="true"><span class="ghost-name">' + esc(t('ghost.label', { name: ghost.name })) + '</span><span class="ghost-track"><i></i></span></span>' : '') +
      '<span class="row" id="dbar"></span></div>' +
      '<div class="split"><div id="ded"></div><div class="out" id="dout" aria-live="polite">' + esc(t('site.defi_help')) + '</div></div></div>');
    $('#defi').appendChild(area);
    const timerEl = $('#timer');
    const ghostEl = $('.ghost', area);
    const tick = () => {
      const rem = d.time - (Date.now() - start) / 1000;
      timerEl.textContent = rem >= 0 ? fmtTime(rem) : '+' + fmtTime(-rem);
      timerEl.classList.toggle('late', rem < 0);
      if (ghostEl) {
        const p = Math.min(1, (Date.now() - start) / ghost.ms);
        $('i', ghostEl).style.transform = 'scaleX(' + p.toFixed(3) + ')';
        ghostEl.classList.toggle('arrived', p >= 1);
      }
    };
    tick();
    timers.push(setInterval(tick, 250));
    const out = $('#dout');
    // Défi réussi : le chrono affiche le temps réalisé, et la suite remplace Vérifier / Abandonner.
    // ms : temps en millisecondes (en ligne) ; la CLI ne donne que des secondes (exact = false)
    const finish = (ms, inTime, record, exact) => {
      const shown = exact ? fmtMs(ms) : fmtTime(ms / 1000);
      timerEl.textContent = shown;
      timerEl.classList.remove('late');
      timerEl.classList.add('done');
      const list = S.course.defis || [];
      const i = list.findIndex((x) => x.id === id);
      const rest = list.slice(i + 1).concat(list.slice(0, i));
      const next = rest.find((x) => defiBest(x.id) === undefined) || rest[0];
      const actions = () => {
        const row = h('<div class="defi-end-actions"></div>');
        if (next) row.appendChild(h('<a class="btn primary" href="#/defi/' + esc(next.id) + '">' + esc(t('site.defi_next', { title: next.title })) + '</a>'));
        const again = h('<button class="btn" type="button">' + esc(t('site.retry')) + '</button>');
        again.onclick = () => { pageDefi(id); window.scrollTo(0, 0); };
        row.append(again, h('<a class="btn" href="#/defis">' + esc(t('site.all_defis')) + '</a>'));
        return row;
      };
      $('#dbar').replaceChildren();
      out.classList.add('won');
      out.innerHTML = '<div class="defi-end' + (inTime ? '' : ' late') + '"><h2>' + esc(t(inTime ? 'site.defi_done' : 'site.defi_done_late')) + '</h2>' +
        '<p class="defi-end-time"><span class="figure">' + shown + '</span><small class="muted">' + esc(t('site.defi_out_of', { time: fmtTime(d.time) })) + '</small></p>' +
        (record ? '<p class="defi-end-rec">' + esc(t('site.defi_record')) + '</p>' : '') +
        (inTime ? '' : '<p class="muted">' + esc(t('site.defi_late_tip')) + '</p>') +
        (ghost ? '<p class="ghost-result">' + esc(ms < ghost.ms ? t('ghost.beaten', { name: ghost.name, time: fmtMs(ghost.ms - ms) }) : t('ghost.lost', { name: ghost.name, time: fmtMs(ms - ghost.ms) })) + '</p>' : '') + '</div>';
      out.firstChild.appendChild(actions());
      const dare = h('<button class="btn" type="button">' + esc(t('ghost.dare')) + '</button>');
      dare.onclick = () => challengeFriend(d, ms);
      $('.defi-end-actions', out).appendChild(dare);
      confetti();
      sfx('win');
    };
    const verify = async () => {
      out.innerHTML = esc(t('checking_defi'));
      try {
        if (S.mode === 'local') {
          const r = await post('/api/defi/check', { code: ed.value() });
          if (r.status === 'success') {
            stopTimers();
            finish(r.elapsed * 1000, r.in_time, r.record, false);
            rewards(r);
          } else {
            out.innerHTML = resultHtml(Object.assign({ id: d.title }, r));
            sfx('ko');
          }
        } else {
          const mine = splitTests(ed.value())[0];
          const why = tamperReason(mine);
          if (why) throw new Error(why);
          const r = await execute(mine + '\n' + tests, true);
          if (r.status === 'success' && !/FAILED|panicked/.test(r.output) && /test result: ok\. [1-9]\d* passed/.test(r.output)) {
            stopTimers();
            const ms = Date.now() - start;
            const el = Math.floor(ms / 1000);
            const prev = S.stats || staticStats(true);
            const best = local.get('defis', {});
            const bestMs = local.get('defis_ms', {});
            const rec = best[id] === undefined || (bestMs[id] !== undefined ? ms < bestMs[id] : el < best[id]);
            if (rec) { best[id] = Math.min(el, best[id] ?? el); bestMs[id] = ms; local.set('defis', best); local.set('defis_ms', bestMs); }
            verifyOnServer({ action: 'check', kind: 'defi', id, code: mine }).then((v) => {
              const card = $('.defi-end');
              if (!v || !card) return;
              const note = v.valid === false ? serverRefusedHtml(v.reason)
                : v.too_fast ? '<div class="result warn server-no">' + esc(t('site.server_too_fast')) + '</div>'
                : typeof v.ms === 'number' ? '<p class="muted">' + esc(t('site.server_time', { time: fmtMs(v.ms) })) + '</p>' : '';
              if (note) card.querySelector('.defi-end-actions').insertAdjacentHTML('beforebegin', note);
            });
            const days = new Set(local.get('days', []));
            days.add(dayKey(new Date()));
            local.set('days', [...days]);
            S.stats = staticStats();
            rewards({ xp_gained: S.stats.xp - prev.xp, level_up: S.stats.level > prev.level, stats: S.stats, new_badges: newBadges(prev, S.stats) });
            if (earnFreeze()) toast('<b>' + esc(t('streak.freeze_won')) + '</b><br><small>' + esc(t('streak.freeze_won_line', { n: freezeState().n, max: FREEZE_MAX })) + '</small>', 6000);
            finish(ms, ms <= d.time * 1000, rec, true);
          } else {
            out.innerHTML = runOutputHtml(r);
            sfx('ko');
          }
        }
      } catch (e) {
        out.textContent = e.message;
      }
    };
    const ed = editor(code, verify);
    $('#ded').appendChild(ed);
    if (tests) {
      $('#ded').appendChild(h('<details class="tests-ro"><summary>' + esc(t('site.tests_locked')) + '</summary>' +
        '<pre class="code"><code>' + highlight(tests) + '</code></pre></details>'));
    }
    const bCheck = h('<button class="btn primary" type="button">' + esc(t('site.check')) + '</button>');
    bCheck.onclick = verify;
    const bQuit = h('<button class="btn" type="button">' + esc(t('vs.lens.abandon')) + '</button>');
    bQuit.onclick = async () => {
      sfx('gameover');
      if (S.mode === 'local') await post('/api/defi/abandon').catch(() => {});
      location.hash = '#/defis';
    };
    $('#dbar').append(bCheck, bQuit);
  };
}

// ------------------------------------------------------------------ défis de la communauté

/**
 * Des défis proposés par les joueurs : la fonction « verify » vérifie qu'ils tiennent debout (la solution passe
 * les tests, le code de départ non), puis ils attendent une relecture avant d'apparaître ici. Pas de chrono ni
 * d'XP : pour le plaisir et pour s'entraîner. Les réussites restent dans ce navigateur.
 */
let communityCache = { lang: '', at: 0, list: null };
async function communityList() {
  if (!accountEnabled() || !Account.sb) return null;
  if (communityCache.list && communityCache.lang === S.lang && Date.now() - communityCache.at < 300000) return communityCache.list;
  const { data, error } = await Account.sb.rpc('community_list', { lng: S.lang });
  if (error || !Array.isArray(data)) return null;
  communityCache = { lang: S.lang, at: Date.now(), list: data };
  return data;
}
function communityDone() {
  const c = local.get('community', {});
  return c && typeof c === 'object' && !Array.isArray(c) ? c : {};
}

async function pageCommunity(arg) {
  if (arg === 'proposer') return pagePropose();
  if (arg) return pageCommunityDefi(arg);
  app.innerHTML = '<div class="container page">' + pageHead(t('comm.title'), esc(t('comm.lead'))) +
    '<div class="comm-sort" role="group" aria-label="' + esc(t('comm.sort_label')) + '"><button class="btn small" type="button" data-sort="new">' + esc(t('comm.sort_new')) + '</button>' +
    '<button class="btn small" type="button" data-sort="top">' + esc(t('comm.sort_top')) + '</button></div>' +
    '<ol class="menu defis" id="comm-list"><li><p class="muted">' + esc(t('site.loading')) + '</p></li></ol>' +
    '<section class="well comm-propose" aria-labelledby="cp-h"><h2 id="cp-h">' + esc(t('comm.propose_title')) + '</h2>' +
    '<p class="muted">' + esc(t('comm.propose_lead')) + '</p><div id="comm-mine"></div></section></div>';
  const box = $('#comm-list');
  const mine = $('#comm-mine');
  if (!accountEnabled()) {
    box.innerHTML = '<li><p class="muted">' + esc(t('comm.offline')) + '</p></li>';
    mine.innerHTML = '';
    return;
  }
  if (Account.ready) await Account.ready;
  if (Account.user) {
    mine.innerHTML = '<p><a class="btn primary" href="#/communaute/proposer">' + esc(t('comm.propose_cta')) + '</a></p>';
    Account.sb.rpc('my_proposals').then(({ data }) => {
      if (!Array.isArray(data) || !data.length || !$('#comm-mine')) return;
      mine.insertAdjacentHTML('beforeend', '<h3>' + esc(t('comm.mine')) + '</h3><ul class="comm-mine">' + data.map((p) =>
        '<li><span>' + esc(p.title) + (p.status === 'approved' ? '<small class="muted comm-mine-stats">' + esc(t('comm.mine_stats', { s: p.solves || 0, v: p.votes || 0 })) + '</small>' : '') + '</span>' +
        '<small class="comm-status ' + esc(p.status) + '">' + esc(t('comm.status.' + (['pending', 'approved', 'rejected'].includes(p.status) ? p.status : 'pending'))) + '</small></li>').join('') + '</ul>' +
        (data.some((p) => p.status === 'approved') ? '<p class="muted">' + esc(t('comm.author_xp')) + '</p>' : ''));
    });
  } else {
    mine.innerHTML = '<p class="muted">' + esc(t('comm.login')) + '</p>';
  }
  const list = await communityList();
  if (!$('#comm-list')) return;
  const done = communityDone();
  const render = () => {
    const sort = local.get('comm_sort', 'new') === 'top' ? 'top' : 'new';
    document.querySelectorAll('.comm-sort [data-sort]').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.sort === sort)));
    const rows = !list ? [] : sort === 'top' ? list.slice().sort((x, y) => (y.votes || 0) - (x.votes || 0) || (y.solves || 0) - (x.solves || 0)) : list;
    box.innerHTML = !list ? '<li><p class="muted">' + esc(t('comm.error')) + '</p></li>'
      : !list.length ? '<li><p class="muted">' + esc(t('comm.empty')) + '</p></li>'
      : rows.map((d) => '<li><a class="item" href="#/communaute/' + encodeURIComponent(d.id) + '"><span class="num">' + esc(t('comm.num', { n: d.id })) + '</span>' +
        '<span class="t"><h3>' + esc(d.title) + '</h3><p>' + esc(d.description) + '</p></span>' +
        '<span class="meta">' + esc(done[d.id] || d.solved ? t('comm.solved') : d.auteur ? t('comm.by', { name: d.auteur }) : t('comm.by_anon')) +
        '<small class="comm-counts">' + esc(t('comm.counts', { s: d.solves || 0, v: d.votes || 0 })) + '</small></span></a></li>').join('');
  };
  document.querySelectorAll('.comm-sort [data-sort]').forEach((b) => b.addEventListener('click', () => { local.set('comm_sort', b.dataset.sort); render(); }));
  render();
}

async function pageCommunityDefi(id) {
  app.innerHTML = loadingHtml();
  const list = await communityList();
  const d = (list || []).find((x) => String(x.id) === String(id));
  if (!d) {
    app.innerHTML = '<div class="container page"><p><a class="btn small" href="#/communaute">' + esc(t('comm.all')) + '</a></p><p class="muted">' + esc(t('comm.missing')) + '</p></div>';
    return;
  }
  app.innerHTML = '<div class="container page" id="comm"><p><a class="btn small" href="#/communaute">' + esc(t('comm.all')) + '</a></p>' +
    '<div class="page-head" style="margin-top:var(--space-xl)"><h1 class="h-page">' + esc(d.title) + '</h1><p class="lead">' + esc(d.description) + '</p>' +
    '<p class="muted">' + esc(d.auteur ? t('comm.by', { name: d.auteur }) : t('comm.by_anon')) + '</p><div class="comm-vote-row" id="cvote"></div></div>' +
    '<div class="defi-bar"><span class="row" id="cbar"></span></div><div class="split"><div id="ced"></div><div class="out" id="cout" aria-live="polite">' + esc(t('comm.help')) + '</div></div>' +
    '<div class="comm-report-box" id="creport"></div></div>';
  const out = $('#cout');
  const tests = String(d.tests || '');
  // le vote : après avoir réussi le défi (vérifié par le serveur), jamais sur le sien
  const renderVote = () => {
    const row = $('#cvote');
    if (!row) return;
    const counts = '<small class="muted">' + esc(t('comm.counts', { s: d.solves || 0, v: d.votes || 0 })) + '</small>';
    if (!Account.user) { row.innerHTML = counts; return; }
    if (d.mine) { row.innerHTML = counts + '<small class="muted">' + esc(t('comm.vote_own')) + '</small>'; return; }
    row.innerHTML = '<button class="btn small comm-vote" type="button" aria-pressed="' + (d.voted ? 'true' : 'false') + '"' + (d.solved ? '' : ' disabled') + '>' +
      esc(t(d.voted ? 'comm.voted' : 'comm.vote')) + '</button>' + counts + (d.solved ? '' : '<small class="muted">' + esc(t('comm.vote_locked')) + '</small>');
    const b = $('.comm-vote', row);
    b.onclick = async () => {
      b.disabled = true;
      const { data, error } = await Account.sb.rpc('community_vote', { pid: d.id, up: !d.voted });
      if (error) { toast(esc(t('comm.vote_error'))); b.disabled = false; return; }
      d.voted = !d.voted;
      d.votes = Number(data) || 0;
      renderVote();
    };
  };
  renderVote();
  // signaler le défi (contenu illicite, choquant, plagiat…) : lu par la propriétaire du site sur la page d'admin
  const rep = $('#creport');
  if (rep && Account.user && !d.mine) {
    rep.innerHTML = '<details class="comm-report"><summary>' + esc(t('comm.report')) + '</summary><form class="comm-report-form">' +
      '<label class="field"><span>' + esc(t('comm.report_why')) + '</span><textarea name="why" rows="3" minlength="3" maxlength="500" required></textarea></label>' +
      '<p><button class="btn small" type="submit">' + esc(t('comm.report_send')) + '</button></p></form></details>';
    $('form', rep).addEventListener('submit', async (ev) => {
      ev.preventDefault();
      const f = ev.currentTarget;
      const why = f.why.value.trim();
      if (why.length < 3) { f.why.focus(); return; }
      f.querySelector('button').disabled = true;
      const { error } = await Account.sb.rpc('community_report', { pid: d.id, why });
      if (error) {
        f.querySelector('button').disabled = false;
        toast(esc(t(/too_many/.test(error.message) ? 'comm.report_many' : 'comm.report_error')));
        return;
      }
      rep.innerHTML = '<p class="muted">' + esc(t('comm.report_done')) + '</p>';
    });
  } else if (rep && !Account.user) {
    rep.innerHTML = '<p class="muted"><a href="#/confidentialite">' + esc(t('comm.report_guest')) + '</a></p>';
  }
  const check = async () => {
    out.innerHTML = esc(t('checking_defi'));
    try {
      const mine = splitTests(ed.value())[0];
      const why = tamperReason(mine);
      if (why) throw new Error(why);
      const r = await execute(mine + '\n' + tests, true);
      if (r.status === 'success' && !/FAILED|panicked/.test(r.output) && /test result: ok\. [1-9]\d* passed/.test(r.output)) {
        const done = communityDone();
        const first = !done[d.id];
        done[d.id] = dayKey(new Date());
        local.set('community', done);
        out.classList.add('won');
        out.innerHTML = '<div class="defi-end"><h2>' + esc(t('comm.won')) + '</h2><p class="muted">' + esc(t('comm.won_line')) + '</p>' +
          '<div class="defi-end-actions"><a class="btn primary" href="#/communaute">' + esc(t('comm.all')) + '</a></div></div>';
        if (first) confetti();
        sfx('win');
        // compté par le serveur : le nombre de joueurs qui l'ont réussi, et le droit de voter
        if (Account.user && !d.solved) {
          verifyOnServer({ action: 'check', kind: 'community', id: String(d.id), code: ed.value() }).then((v) => {
            if (v && v.valid) {
              d.solved = true;
              d.solves = (d.solves || 0) + 1;
              renderVote();
              out.insertAdjacentHTML('beforeend', '<p class="muted">' + esc(t(d.mine ? 'comm.counted_own' : 'comm.counted')) + '</p>');
            } else if (v && v.reason) {
              out.insertAdjacentHTML('beforeend', serverRefusedHtml(v.reason));
            }
          });
        }
      } else {
        out.classList.remove('won');
        out.innerHTML = runOutputHtml(r);
        sfx('ko');
      }
    } catch (e) {
      out.textContent = e.message;
    }
  };
  const ed = editor(String(d.starter || ''), check);
  $('textarea', ed).setAttribute('aria-label', t('comm.code_label'));
  $('#ced').appendChild(ed);
  if (tests) {
    $('#ced').appendChild(h('<details class="tests-ro"><summary>' + esc(t('site.tests_locked')) + '</summary><pre class="code"><code>' + highlight(tests) + '</code></pre></details>'));
  }
  const b = h('<button class="btn primary" type="button">' + esc(t('site.check')) + '</button>');
  b.onclick = check;
  $('#cbar').append(b);
}

const PROPOSE_TEMPLATE = {
  fr: '/// Renvoie le double de n.\nfn double(n: i32) -> i32 {\n    todo!()\n}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn exemples() {\n        assert_eq!(double(2), 4);\n        assert_eq!(double(-3), -6);\n    }\n}\n',
  en: '/// Returns twice n.\nfn double(n: i32) -> i32 {\n    todo!()\n}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn examples() {\n        assert_eq!(double(2), 4);\n        assert_eq!(double(-3), -6);\n    }\n}\n',
};

async function pagePropose() {
  app.innerHTML = '<div class="container page"><p><a class="btn small" href="#/communaute">' + esc(t('comm.all')) + '</a></p>' +
    pageHead(t('comm.propose_title'), esc(t('comm.propose_rules'))) + '<div id="prop"></div></div>';
  if (Account.ready) await Account.ready;
  const box = $('#prop');
  if (!box) return;
  if (!accountEnabled() || !Account.user) {
    box.innerHTML = '<p class="muted">' + esc(t('comm.login')) + '</p>';
    return;
  }
  const draft = local.get('propose', {});
  box.innerHTML = '<form class="propose" novalidate>' +
    '<label class="field"><span>' + esc(t('comm.f_title')) + '</span><input name="title" minlength="3" maxlength="60" required value="' + esc(draft.title || '') + '"></label>' +
    '<label class="field"><span>' + esc(t('comm.f_desc')) + '</span><textarea name="description" minlength="10" maxlength="600" rows="3" required>' + esc(draft.description || '') + '</textarea></label>' +
    '<div class="field"><span id="pc-l">' + esc(t('comm.f_code')) + '</span><div id="pc"></div></div>' +
    '<div class="field"><span id="ps-l">' + esc(t('comm.f_solution')) + '</span><div id="ps"></div></div>' +
    '<p><button class="btn primary" type="submit">' + esc(t('comm.send')) + '</button></p><div class="out" id="pout" aria-live="polite"></div></form>';
  const form = $('form', box);
  const code = editor(draft.code || PROPOSE_TEMPLATE[S.lang] || PROPOSE_TEMPLATE.fr, () => form.requestSubmit());
  const sol = editor(draft.solution || '', () => form.requestSubmit());
  $('textarea', code).setAttribute('aria-labelledby', 'pc-l');
  $('textarea', sol).setAttribute('aria-labelledby', 'ps-l');
  $('#pc', form).appendChild(code);
  $('#ps', form).appendChild(sol);
  const save = () => local.set('propose', { title: form.title.value, description: form.description.value, code: code.value(), solution: sol.value() });
  form.addEventListener('input', save);
  let busy = false;
  form.addEventListener('submit', async (ev) => {
    ev.preventDefault();
    // un seul envoi à la fois (Ctrl+Entrée dans l'éditeur contourne le bouton désactivé)
    if (busy) return;
    busy = true;
    const out = $('#pout', form);
    const btn = $('button[type=submit]', form);
    save();
    btn.disabled = true;
    out.textContent = t('comm.sending');
    const r = await verifyOnServer({ action: 'propose', kind: 'community', id: 'new', title: form.title.value, description: form.description.value, code: code.value(), solution: sol.value() });
    const reason = !r ? 'error' : r.valid ? 'ok' : String(r.reason || 'error');
    const known = ['ok', 'fields', 'no_tests', 'tamper', 'too_many', 'duplicate', 'solution_fails', 'starter_passes'];
    const msg = '<div class="result ' + (reason === 'ok' ? 'ok' : 'warn') + '">' + esc(t('comm.r.' + (known.includes(reason) ? reason : 'error'))) + '</div>';
    if (reason === 'ok') {
      // envoyé : le formulaire disparaît, on ne renvoie pas le même défi par erreur
      local.set('propose', {});
      sfx('win');
      box.innerHTML = msg + '<p><a class="btn small" href="#/communaute">' + esc(t('comm.all')) + '</a></p>';
      return;
    }
    out.innerHTML = msg;
    btn.disabled = false;
    busy = false;
  });
}

// ------------------------------------------------------------------ bug du jour

/**
 * Bug du jour : chaque jour à minuit, le même code cassé pour tout le monde. Cinq minutes, cinq compilations.
 * Le bug est tiré de la date (aucun serveur) : n° 1 le 1er décembre 2026, puis un ordre mélangé une fois pour
 * toutes, qui repart du début quand la liste est épuisée. Ajouter des bugs change l'ordre : à faire en fin de cycle.
 * Partie gardée dans localStorage (rouille.bug), une par jour ; une réussite compte comme un jour joué (série).
 */
const BUG_EPOCH = Date.UTC(2026, 11, 1);
const BUG_TIME = 300;
const BUG_TRIES = 5;

/** Ordre de tirage : un mélange à graine fixe, le même que la fonction verify (site/test/verify.js le vérifie). */
function bugOrder(len) {
  let x = 20261201;
  const rnd = () => { x = (x + 0x6d2b79f5) | 0; let r = Math.imul(x ^ (x >>> 15), 1 | x); r = (r + Math.imul(r ^ (r >>> 7), 61 | r)) ^ r; return ((r ^ (r >>> 14)) >>> 0) / 4294967296; };
  const order = Array.from({ length: len }, (_, i) => i);
  for (let i = order.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [order[i], order[j]] = [order[j], order[i]]; }
  return order;
}
/** Numéro du bug d'un jour (AAAA-MM-JJ) : 1 le 1er décembre 2026. */
function bugDayNumber(day) {
  const [y, m, d] = day.split('-').map(Number);
  return Math.max(1, Math.floor((Date.UTC(y, m - 1, d) - BUG_EPOCH) / 864e5) + 1);
}

function bugToday(d = new Date()) {
  const list = S.course.bugs || [];
  if (!list.length) return null;
  const day = dayKey(d);
  const n = bugDayNumber(day);
  return { n, day, bug: list[bugOrder(list.length)[(n - 1) % list.length]] };
}

function bugRecord(day) {
  return local.get('bug', {})[day] || null;
}
function saveBug(day, rec) {
  const all = local.get('bug', {});
  all[day] = rec;
  // on ne garde que les 60 derniers jours
  const keep = Object.keys(all).sort().slice(-60);
  local.set('bug', Object.fromEntries(keep.map((k) => [k, all[k]])));
}

/** Les cases de la partie : une par compilation, rouge ratée, verte réussie, vide pas encore jouée. */
function bugTriesHtml(tries) {
  const used = tries.length;
  return '<ol class="bug-tries" aria-label="' + esc(t('bug.tries', { n: used, max: BUG_TRIES })) + '">' +
    Array.from({ length: BUG_TRIES }, (_, i) => '<li class="bug-try' + (tries[i] ? ' ' + tries[i] : '') + '"></li>').join('') + '</ol>';
}

function untilMidnight() {
  const now = new Date();
  const next = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1);
  const s = Math.max(0, Math.floor((next - now) / 1000));
  return Math.floor(s / 3600) + ':' + pad2(Math.floor(s / 60) % 60) + ':' + pad2(s % 60);
}

async function shareBug(today, rec) {
  const url = ((window.ROUILLE_CONFIG && window.ROUILLE_CONFIG.siteUrl) || location.href.split('#')[0]) + '#/bug';
  const grid = rec.tries.map((x) => (x === 'ok' ? '\u{1F7E9}' : '\u{1F7E5}')).join('');
  // la grille est posée après t(), qui retire les pictogrammes des textes de l'interface
  const text = t('bug.share_text', { n: today.n, grid: '{grid}', score: rec.won ? rec.tries.length : 'X', max: BUG_TRIES, time: rec.won ? fmtTime(rec.ms / 1000) : '-' }).replace('{grid}', grid);
  return shareText(text, url, t('bug.copied'));
}

/** Texte d'agenda : antislash, point-virgule, virgule et retour à la ligne échappés (RFC 5545). */
function icsText(s) {
  return String(s).replace(/[\\;,]/g, (c) => '\\' + c).replace(/\r?\n/g, '\\n');
}
/**
 * Rappel quotidien sans serveur : un fichier d'agenda (.ics) avec un rendez-vous chaque jour à l'heure choisie,
 * à l'heure locale de l'appareil, et le lien du Bug du jour. Rien n'est envoyé nulle part.
 */
function downloadReminder(hhmm) {
  const [hh, mm] = /^\d{2}:\d{2}$/.test(hhmm) ? hhmm.split(':') : ['18', '00'];
  const now = new Date();
  const date = now.getFullYear() + pad2(now.getMonth() + 1) + pad2(now.getDate());
  const stamp = now.toISOString().replace(/[-:]/g, '').replace(/\.\d+/, '');
  const url = ((window.ROUILLE_CONFIG && window.ROUILLE_CONFIG.siteUrl) || location.href.split('#')[0]) + '#/bug';
  const lines = [
    'BEGIN:VCALENDAR', 'VERSION:2.0', 'PRODID:-//Rouille Academy//Bug du jour//' + S.lang.toUpperCase(), 'CALSCALE:GREGORIAN', 'BEGIN:VEVENT',
    'UID:bug-du-jour-' + date + '-' + Math.random().toString(36).slice(2, 10) + '@rouille-academy',
    'DTSTAMP:' + stamp, 'DTSTART:' + date + 'T' + hh + mm + '00', 'DURATION:PT10M', 'RRULE:FREQ=DAILY',
    'SUMMARY:' + icsText(t('reminder.summary')), 'DESCRIPTION:' + icsText(t('reminder.description') + ' ' + url), 'URL:' + url,
    'BEGIN:VALARM', 'ACTION:DISPLAY', 'DESCRIPTION:' + icsText(t('reminder.summary')), 'TRIGGER:PT0M', 'END:VALARM',
    'END:VEVENT', 'END:VCALENDAR', '',
  ];
  const a = document.createElement('a');
  // lignes de plus de 75 caractères repliées (RFC 5545 : la suite commence par une espace)
  const fold = (l) => (l.length <= 74 ? l : l.match(/.{1,73}/gu).join('\r\n '));
  a.href = URL.createObjectURL(new Blob([lines.map(fold).join('\r\n')], { type: 'text/calendar;charset=utf-8' }));
  a.download = 'rouille-bug-du-jour.ics';
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  toast(esc(t('reminder.done', { time: hh + ':' + mm })));
}
function reminderHtml() {
  const push = pushSupported() && accountEnabled();
  return '<form class="reminder" data-reminder><label>' + esc(t('reminder.label')) + ' <input type="time" name="at" value="' + esc(local.get('reminder_at', '18:00')) + '" step="3600" required></label>' +
    (push ? '<button class="btn primary" type="button" data-push>' + esc(t(local.get('push_on', false) ? 'push.off' : 'push.on')) + '</button>' : '') +
    '<button class="btn" type="submit">' + esc(t('reminder.button')) + '</button>' +
    '<small class="muted" data-push-msg aria-live="polite">' + esc(push ? t(local.get('push_on', false) ? 'push.note_on' : 'push.note') : t('reminder.note')) + '</small></form>';
}
function bindReminder(root) {
  const f = $('[data-reminder]', root);
  if (!f) return;
  f.addEventListener('submit', (ev) => {
    ev.preventDefault();
    const at = f.elements.at.value;
    local.set('reminder_at', at);
    downloadReminder(at);
  });
  const b = $('[data-push]', f);
  if (b) {
    b.addEventListener('click', () => togglePush(b, f));
    // notifications déjà actives : la nouvelle heure part tout de suite au serveur
    f.elements.at.addEventListener('change', () => { if (local.get('push_on', false)) togglePush(b, f, true); });
  }
}

// ------------------------------------------------------------------ notifications push

/**
 * Un rappel chaque jour, à l'heure choisie, si le Bug du jour n'est pas encore joué. Il faut un compte : la
 * fonction Supabase « push » garde l'abonnement de ce navigateur et l'heure (voir supabase/functions/push).
 * Sur iPhone, le site doit d'abord être ajouté à l'écran d'accueil.
 */
function pushSupported() {
  return 'serviceWorker' in navigator && 'PushManager' in window && 'Notification' in window && S.mode === 'static';
}
function b64ToBytes(s) {
  const b = atob((s + '='.repeat((4 - (s.length % 4)) % 4)).replace(/-/g, '+').replace(/_/g, '/'));
  return Uint8Array.from(b, (c) => c.charCodeAt(0));
}
async function togglePush(btn, form, update = false) {
  const msg = $('[data-push-msg]', form);
  const say = (key, args) => { if (msg) msg.textContent = t(key, args); };
  await Account.ready;
  if (!Account.sb || !Account.user) return say('push.need_account');
  btn.disabled = true;
  try {
    const reg = await navigator.serviceWorker.register('sw.js');
    await navigator.serviceWorker.ready;
    const old = await reg.pushManager.getSubscription();
    if (local.get('push_on', false) && !update) {
      if (old) {
        await Account.sb.functions.invoke('push', { body: { action: 'unsubscribe', endpoint: old.endpoint } });
        await old.unsubscribe();
      }
      local.set('push_on', false);
      btn.textContent = t('push.on');
      return say('push.done_off');
    }
    if ((await Notification.requestPermission()) !== 'granted') return say('push.denied');
    const { data: k, error: ke } = await Account.sb.functions.invoke('push', { body: { action: 'key' } });
    if (ke || !k || typeof k.key !== 'string') return say('push.unavailable');
    const sub = old || await reg.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: b64ToBytes(k.key) });
    const at = form.elements.at.value || '18:00';
    local.set('reminder_at', at);
    const hour = Number(at.split(':')[0]) || 0;
    const tz = Intl.DateTimeFormat().resolvedOptions().timeZone || 'UTC';
    const { data: done, error } = await Account.sb.functions.invoke('push', { body: { action: 'subscribe', sub: sub.toJSON(), hour, tz, lang: S.lang } });
    if (error) return say('push.unavailable');
    local.set('push_on', true);
    btn.textContent = t('push.off');
    say(done && done.test ? 'push.done_on_test' : 'push.done_on', { hour: String(hour).padStart(2, '0') + ':00' });
  } catch (e) {
    say('push.unavailable');
  } finally {
    btn.disabled = false;
  }
}

async function bugSolution(id) {
  const rel = 'solutions/bugs/' + id + '.rs';
  const r = await fetch(asset(S.lang === 'fr' ? rel : 'course/' + S.lang + '/' + rel), FRESH);
  if (!r.ok) throw new Error(rel);
  return r.text();
}

/** La partie est finie : le résultat, le partage et le compte à rebours jusqu'au prochain bug. */
function bugEnd(today, rec) {
  const box = $('#bug-end');
  if (!box) return;
  const why = rec.won ? '' : { time: 'bug.lost_time', tries: 'bug.lost_tries', quit: 'bug.lost_quit' }[rec.why] || 'bug.lost_tries';
  box.innerHTML = '<div class="defi-end' + (rec.won ? '' : ' late') + '"><h2>' + esc(t(rec.won ? 'bug.won' : 'bug.lost')) + '</h2>' +
    bugTriesHtml(rec.tries) +
    '<p>' + esc(rec.won ? t('bug.won_line', { n: rec.tries.length, max: BUG_TRIES, time: fmtMs(rec.ms) }) : t(why)) + '</p>' +
    '<p class="muted" id="bug-next">' + esc(t('bug.next', { time: untilMidnight() })) + '</p>' +
    '<div class="defi-end-actions"><button class="btn primary" type="button" data-bug-share>' + esc(t('bug.share')) + '</button>' +
    '<a class="btn" href="#/defis">' + esc(t('site.defis_cta')) + '</a><a class="btn" href="#/parcours">' + esc(t('site.nav.path')) + '</a></div>' +
    reminderHtml() + '</div>';
  $('[data-bug-share]', box).addEventListener('click', () => shareBug(today, rec));
  bindReminder(box);
  const next = $('#bug-next');
  timers.push(setInterval(() => {
    if (dayKey(new Date()) !== today.day) return route();
    next.textContent = t('bug.next', { time: untilMidnight() });
  }, 1000));
  if (!rec.won) {
    bugSolution(today.bug.id).then((code) => {
      const sol = $('#bug-sol');
      if (!sol) return;
      sol.innerHTML = '<details class="bug-sol"><summary>' + esc(t('bug.solution')) + '</summary><pre class="code"><code>' +
        highlight(splitTests(code)[0].replace(/^\/\/[^\n]*\n\n/, '').trim()) + '</code></pre></details>';
    }).catch(() => {});
  }
}

async function pageBug() {
  const today = bugToday();
  if (!today) return pageHome();
  const { bug } = today;
  app.innerHTML = '<div class="container page" id="bug">' + pageHead(t('bug.heading', { n: today.n, title: bug.title }), esc(t('bug.lead'))) +
    '<div class="well brief lesson" id="brief"></div><div id="bug-play"></div><div id="bug-sol"></div>' +
    '<section class="bug-rank" id="bug-rank" aria-live="polite"></section></div>';
  bugRanking(today);
  let src = '';
  try {
    src = await (await fetch(asset('course/' + S.lang + '/' + bug.file), FRESH)).text();
  } catch (e) {
    return toast(esc(e.message));
  }
  if (!$('#bug')) return;
  // l'énoncé : les commentaires du début, sans la ligne de titre
  const brief = [];
  for (const line of src.replace(/\r/g, '').split('\n').slice(1)) {
    if (!line.startsWith('//')) break;
    brief.push(line.replace(/^\/\/ ?/, ''));
  }
  $('#brief').innerHTML = markdown(brief.join('\n').trim());
  const [broken, tests] = splitTests(src.replace(/^(\/\/[^\n]*\n)+\n?/, ''));
  let rec = bugRecord(today.day);
  const play = $('#bug-play');

  const show = () => {
    play.innerHTML = '<div id="bug-end" class="out won bug-end"></div>';
    bugEnd(today, rec);
  };
  if (rec && rec.done) return show();
  if (!rec) {
    play.innerHTML = reviewLineHtml() + '<div class="well intro" id="intro"><div><span class="figure">' + fmtTime(BUG_TIME) + '</span><br><small class="muted">' +
      esc(t('bug.rules', { max: BUG_TRIES })) + '</small></div><p>' + esc(t('bug.ready')) + '</p><div><button class="btn primary" type="button" data-bug-go>' +
      esc(t('bug.go')) + '</button></div></div>';
    await new Promise((ok) => $('[data-bug-go]', play).addEventListener('click', ok, { once: true }));
    rec = { n: today.n, id: bug.id, start: Date.now(), tries: [], code: broken };
    saveBug(today.day, rec);
    verifyOnServer({ action: 'start', kind: 'bug', id: bug.id, day: today.day });
    sfx('go');
  }

  play.innerHTML = '<div class="defi-bar"><span class="timer" id="timer" role="timer"></span><span id="bug-tries"></span><span class="row" id="bbar"></span></div>' +
    '<div class="split"><div id="bed"></div><div class="out" id="bout" aria-live="polite">' + esc(t('bug.help')) + '</div></div>';
  const timerEl = $('#timer');
  const out = $('#bout');
  const triesEl = $('#bug-tries');
  const drawTries = () => { triesEl.innerHTML = bugTriesHtml(rec.tries); };
  drawTries();
  let busy = false;
  const end = (won, why) => {
    stopTimers();
    Object.assign(rec, { done: true, won, why, ms: won ? Date.now() - rec.start : undefined });
    saveBug(today.day, rec);
    if (won) {
      confetti();
      sfx('win');
      if (S.mode === 'static') {
        const prev = S.stats || staticStats(true);
        const days = new Set(local.get('days', []));
        days.add(today.day);
        local.set('days', [...days]);
        S.stats = staticStats();
        rewards({ stats: S.stats, new_badges: newBadges(prev, S.stats) });
        scheduleSync();
      }
    } else {
      sfx('gameover');
    }
    show();
  };
  const tick = () => {
    const rem = BUG_TIME - (Date.now() - rec.start) / 1000;
    timerEl.textContent = fmtTime(rem);
    timerEl.classList.toggle('late', rem < 60);
    if (rem <= 0 && !busy) end(false, 'time');
  };
  tick();
  if (rec.done) return;
  timers.push(setInterval(tick, 250));

  const compile = async () => {
    if (busy || rec.done) return;
    const mine = splitTests(ed.value())[0];
    const why = tamperReason(mine);
    if (why) { out.textContent = why; return; }
    busy = true;
    bCompile.disabled = true;
    out.innerHTML = esc(t('bug.compiling'));
    try {
      const r = await execute(mine + '\n' + tests, true);
      if (rec.done) return;
      const ok = r.status === 'success' && !/FAILED|panicked/.test(r.output) && /test result: ok\. [1-9]\d* passed/.test(r.output);
      rec.tries.push(ok ? 'ok' : 'ko');
      rec.code = mine;
      saveBug(today.day, rec);
      drawTries();
      if (ok) {
        end(true);
        verifyOnServer({ action: 'check', kind: 'bug', id: bug.id, day: today.day, code: mine }).then((v) => {
          const card = $('#bug-end .defi-end');
          if (v && card) {
            const note = v.valid === false
              ? (v.reason === 'late' || v.reason === 'no_start' ? '<div class="result warn server-no">' + esc(v.reason === 'late' ? t('bug.server_late') : t('bug.server_no_start')) + '</div>' : serverRefusedHtml(v.reason))
              : typeof v.ms === 'number' ? '<p class="muted">' + esc(t('site.server_time', { time: fmtMs(v.ms) })) + '</p>' : '';
            if (note) card.querySelector('.defi-end-actions').insertAdjacentHTML('beforebegin', note);
          }
          if (v) bugRanking(today);
        });
        return;
      }
      out.innerHTML = runOutputHtml(r);
      sfx('ko');
      if (rec.tries.length >= BUG_TRIES) end(false, 'tries');
    } catch (e) {
      out.textContent = e.message; // réseau : la compilation ne compte pas
    } finally {
      busy = false;
      bCompile.disabled = false;
    }
  };
  const ed = editor(rec.code || broken, compile);
  $('#bed').appendChild(ed);
  if (tests) {
    $('#bed').appendChild(h('<details class="tests-ro"><summary>' + esc(t('site.tests_locked')) + '</summary>' +
      '<pre class="code"><code>' + highlight(tests) + '</code></pre></details>'));
  }
  const bCompile = h('<button class="btn primary" type="button">' + esc(t('bug.compile')) + '</button>');
  bCompile.onclick = compile;
  const bQuit = h('<button class="btn" type="button">' + esc(t('vs.lens.abandon')) + '</button>');
  bQuit.onclick = () => end(false, 'quit');
  $('#bbar').append(bCompile, bQuit);
}

/** Le classement du jour : les plus rapides, temps mesuré par le serveur (inscrits au classement seulement). */
async function bugRanking(today) {
  const box = $('#bug-rank');
  if (!box || !accountEnabled()) return;
  await Account.ready;
  if (!Account.sb || !$('#bug-rank')) return;
  const { data, error } = await Account.sb.rpc('bug_leaderboard', { d: today.day, lim: 20 });
  if (!$('#bug-rank')) return;
  const rows = !error && Array.isArray(data) ? data.filter((r) => r && typeof r.pseudo === 'string' && Number.isFinite(r.ms)) : null;
  const hint = !Account.user ? t('bug.rank_guest') : !Account.ranking ? t('bug.rank_join') : '';
  const fastest = rows && rows.length ? Math.max(1, rows[0].ms) : 1;
  const row = (r, i) => '<li class="hs-row' + (Number(r.rang) <= 3 ? ' r' + Number(r.rang) : '') + (r.moi ? ' me' : '') + '" style="--i:' + Math.min(i, 20) + '">' +
    '<span class="hs-rank">' + Number(r.rang) + '</span>' + rankFace(r) +
    '<span class="hs-name"><span class="hs-who"><b>' + esc(r.pseudo) + '</b>' + (r.moi ? '<span class="rank-you">' + esc(t('site.rank_you')) + '</span>' : '') + '</span></span>' +
    '<span class="hs-bar" aria-hidden="true"><i style="transform:scaleX(' + (fastest / Math.max(1, r.ms)).toFixed(3) + ')"></i></span>' +
    '<span class="hs-xp">' + esc(fmtMs(r.ms)) + '</span></li>';
  // tant que la base n'a pas la fonction (schema.sql pas encore relancé), on n'affiche rien
  if (!rows) { box.innerHTML = ''; return; }
  box.innerHTML = '<div class="head"><h2>' + esc(t('bug.rank_title')) + '</h2><p class="lead">' + esc(t('bug.rank_lead')) + '</p></div>' +
    (hint ? '<p class="muted">' + esc(hint) + '</p>' : '') +
    (rows.length ? '<ol class="hs">' + rows.map(row).join('') + '</ol>' : '<p class="lead">' + esc(t('bug.rank_empty')) + '</p>');
}

/** Le rappel sur l'accueil : le bug du jour et où on en est. */
function bugHomeHtml() {
  const today = bugToday();
  if (!today) return '';
  const rec = bugRecord(today.day);
  const line = !rec || !rec.done ? t('bug.home_todo') : rec.won ? t('bug.home_won', { n: rec.tries.length, max: BUG_TRIES }) : t('bug.home_lost');
  return '<section class="section tight bug-home" aria-labelledby="bug-h"><div class="container bug-home-in">' +
    '<div><h2 id="bug-h">' + esc(t('bug.heading', { n: today.n, title: today.bug.title })) + '</h2><p class="lead">' + esc(line) + '</p>' + reviewLineHtml() + '</div>' +
    (rec && rec.done ? bugTriesHtml(rec.tries) : '') +
    '<a class="btn' + (rec && rec.done ? '' : ' primary') + '" href="#/bug">' + esc(t(rec && rec.done ? 'bug.home_see' : 'bug.home_cta')) + '</a></div></section>';
}

// ------------------------------------------------------------------ dictionnaire des erreurs

/** Confidentialité et mentions légales : un texte par langue, dans course/<langue>/legal.md. */
async function pageLegal() {
  app.innerHTML = '<div class="container page"><article class="lesson legal-page" id="legal">' + loadingHtml() + '</article></div>';
  let md = '';
  try {
    const r = await fetch(asset('course/' + S.lang + '/legal.md'), FRESH);
    md = r.ok ? await r.text() : '';
  } catch (_) { /* rien */ }
  const box = $('#legal');
  if (box) box.innerHTML = markdown(md || '# ' + t('site.foot_privacy'));
}

/**
 * Raretés du carnet : les erreurs qu'on croise dès les premiers exercices sont communes ; celles qui ne
 * tombent qu'avec les durées de vie, l'unsafe ou l'async sont rares, voire légendaires.
 */
const RARITY = {
  common: ['E0308', 'E0382', 'E0425', 'E0599', 'E0277', 'E0384', 'E0502', 'E0061', 'E0433', 'E0412', 'E0369'],
  uncommon: ['E0106', 'E0499', 'E0596', 'E0507', 'E0282', 'E0063', 'E0423', 'E0432', 'E0505', 'E0614', 'E0618', 'E0004'],
  rare: ['E0597', 'E0515', 'E0373', 'E0023', 'E0283', 'E0434', 'E0689', 'E0601', 'E0765'],
  legendary: ['E0716', 'E0072', 'E0133', 'E0728'],
};
const RARITIES = ['common', 'uncommon', 'rare', 'legendary'];
function rarityOf(code) {
  for (const r of RARITIES) if (RARITY[r].includes(code)) return r;
  return 'rare';
}

/**
 * Les accessoires de Ferris : chacun se gagne avec un badge, se choisit dans le profil et se porte sur le
 * crabe de l'en-tête. Le choix suit le compte.
 */
const WEAR = [
  { id: 'cap', badge: 'first_step', svg: '<path d="M8 7.2c0-2.4 1.8-3.9 4-3.9s4 1.5 4 3.9z"/><path d="M15.6 6.2h3.2v1.1h-3.2z"/>' },
  { id: 'glasses', badge: 'quiz1', svg: '<g fill="none" stroke="currentColor" stroke-width="1"><circle cx="9.5" cy="12" r="2"/><circle cx="14.5" cy="12" r="2"/><path d="M11.5 12h1"/></g>' },
  { id: 'bow', badge: 'owner', svg: '<path d="M12 15.8l-2.6-1.4v2.8zm0 0l2.6-1.4v2.8z"/><circle cx="12" cy="15.8" r=".7"/>' },
  { id: 'hardhat', badge: 'builder', svg: '<path d="M7.6 7c0-2.6 2-4.3 4.4-4.3s4.4 1.7 4.4 4.3z"/><path d="M6.6 6.6h10.8v1.1H6.6z"/>' },
  { id: 'crown', badge: 'complete', svg: '<path d="M8.4 7.2L7.8 2.8l2.2 2L12 2.2l2 2.6 2.2-2-.6 4.4z"/>' },
];
function wearUnlocked() {
  const on = new Set(((S.stats && S.stats.badges) || []).filter((b) => b.unlocked).map((b) => b.id));
  return WEAR.filter((w) => on.has(w.badge)).map((w) => w.id);
}
/** L'accessoire porté, s'il est toujours gagné. */
function wearOn() {
  const w = local.get('wear', {});
  const id = w && typeof w.id === 'string' ? w.id : '';
  return id && wearUnlocked().includes(id) ? id : '';
}
function wearSvg(id) {
  const w = WEAR.find((x) => x.id === id);
  return w ? '<svg class="wear wear-' + id + '" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">' + w.svg + '</svg>' : '';
}
function wearHtml() {
  const got = wearUnlocked();
  const cur = wearOn();
  const opt = (id, label, locked, hint) => '<li><button type="button" class="well wear-pick" data-wear="' + id + '" aria-pressed="' + (cur === id) + '"' + (locked ? ' disabled' : '') + '>' +
    '<span class="wear-crab" aria-hidden="true">' + CRAB + (id ? wearSvg(id) : '') + '</span><b>' + esc(label) + '</b>' + (hint ? '<small>' + esc(hint) + '</small>' : '') + '</button></li>';
  return '<section class="wear-box" aria-labelledby="wear-h"><div class="head"><h2 id="wear-h">' + esc(t('wear.title')) + '</h2></div><p class="muted">' + esc(t('wear.lead')) + '</p><ul class="wear-list">' +
    opt('', t('wear.none'), false, '') +
    WEAR.map((w) => opt(w.id, t('wear.' + w.id), !got.includes(w.id), got.includes(w.id) ? '' : t('wear.locked', { badge: t('badge.' + w.badge + '.name') }))).join('') + '</ul></section>';
}
function bindWear(box) {
  box.querySelectorAll('[data-wear]').forEach((b) => b.addEventListener('click', () => {
    local.set('wear', { id: b.dataset.wear, at: new Date().toISOString() });
    box.querySelectorAll('[data-wear]').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    renderHeader();
  }));
}

function pageErrors() {
  const entries = Object.entries(S.errors);
  const c = notebook();
  const codes = entries.filter(([k]) => /^E\d{4}$/.test(k)).map(([k]) => k);
  const caught = codes.filter((k) => c[k]).length;
  // les erreurs capturées hors du dictionnaire comptent aussi
  const extra = Object.keys(c).filter((k) => !S.errors[k]);
  app.innerHTML = '<div class="container page">' + pageHead(t('site.nav.errors'), esc(t('site.errors_lead'))) +
    '<section class="well carnet" aria-labelledby="carnet-h"><div><h2 id="carnet-h">' + esc(t('carnet.title')) + '</h2>' +
    '<p class="carnet-n"><span class="figure">' + caught + '</span> ' + esc(t('carnet.count', { total: codes.length })) + '</p>' +
    '<p class="muted">' + esc(t(caught ? 'carnet.lead' : 'carnet.empty')) + (extra.length ? ' ' + esc(t('carnet.extra', { list: extra.join(', ') })) : '') + '</p></div>' +
    '<div class="carnet-bar" aria-hidden="true"><i style="transform:scaleX(' + (codes.length ? caught / codes.length : 0).toFixed(3) + ')"></i></div>' +
    '<ul class="rarity-row">' + RARITIES.map((r) => {
      const all = codes.filter((k) => rarityOf(k) === r);
      return '<li class="rarity-' + r + '"><b>' + esc(t('rarity.' + r + '.many')) + '</b> ' + all.filter((k) => c[k]).length + '/' + all.length + '</li>';
    }).join('') + '</ul>' +
    '<label class="carnet-only"><input type="checkbox" id="only"> ' + esc(t('carnet.only')) + '</label>' +
    (S.mode === 'static' && errDue().length ? '<p class="carnet-review"><a class="btn small primary" href="#/revision">' + esc(t('errrev.cta', { n: errDue().length })) + '</a></p>' : '') + '</section>' +
    '<input class="search" id="q" type="search" aria-label="' + esc(t('site.search_label')) + '" placeholder="' + esc(t('site.search')) + '"><ul class="errs" id="errs"></ul></div>';
  const render = () => {
    const q = $('#q').value.toLowerCase();
    const only = $('#only').checked;
    $('#errs').innerHTML = entries
      .filter(([k, e]) => (!q || (k + ' ' + e.title + ' ' + e.explain).toLowerCase().includes(q)) && (!only || c[k]))
      .map(([k, e]) => {
        const got = c[k];
        const tag = /^E\d{4}$/.test(k) ? '<small class="tag rarity rarity-' + rarityOf(k) + '">' + esc(t('rarity.' + rarityOf(k))) + '</small><small class="carnet-tag' + (got ? ' got' : '') + '">' +
          esc(got ? t('carnet.got', { date: got.first, n: got.n }) : t('carnet.not_yet')) + '</small>' : '';
        return '<li' + (got ? ' class="got"' : '') + '><div><code>' + esc(k) + '</code>' + tag + '</div><div><b>' + esc(e.title) + '</b><p>' + inline(e.explain) + '</p>' + (e.fix ? '<p class="fix">' + inline(e.fix) + '</p>' : '') +
          (/^E\d{4}$/.test(k) ? '<a href="https://doc.rust-lang.org/error_codes/' + k + '.html" target="_blank" rel="noopener">' + esc(t('site.doc_link', { code: k })) + '</a>' : '') + '</div></li>';
      })
      .join('') || '<li><p class="muted">' + esc(t('carnet.none')) + '</p></li>';
  };
  $('#q').addEventListener('input', render);
  $('#only').addEventListener('change', render);
  render();
}

// ------------------------------------------------------------------ duel en direct

/**
 * Duel (#/duel) : deux joueurs, le même défi officiel, au même moment. Le premier dont le code passe tous les tests
 * gagne. C'est le serveur qui tranche (fonction « verify », kind duel) et qui donne l'heure de départ ; le site se
 * contente de relire l'état du duel toutes les deux secondes (duel_state).
 */
async function pageDuel(code) {
  app.innerHTML = '<div class="container page" id="duel"><p class="duel-back"><a class="btn small" href="#/defis">' + esc(t('site.all_defis')) + '</a></p>' +
    pageHead(t('duel.title'), esc(t('duel.lead'))) + '<div id="duel-box"></div></div>';
  const box = $('#duel-box');
  if (!accountEnabled()) { box.innerHTML = '<p class="muted">' + esc(t('comm.offline')) + '</p>'; return; }
  if (Account.ready) await Account.ready;
  if (!$('#duel-box')) return;
  if (!Account.user) {
    box.innerHTML = '<div class="well duel-card"><p>' + esc(t('duel.login')) + '</p><button class="btn primary" type="button" data-login>' + esc(t('site.login')) + '</button></div>';
    return;
  }
  const defis = (S.course.defis || []);
  if (!code) {
    box.innerHTML = '<div class="well duel-card"><div><h2>' + esc(t('duel.new_title')) + '</h2><p>' + esc(t('duel.new_line')) + '</p></div>' +
      '<button class="btn primary" type="button" id="duel-new">' + esc(t('duel.create')) + '</button></div>';
    $('#duel-new').onclick = async (ev) => {
      const b = ev.currentTarget;
      if (!defis.length) return;
      b.disabled = true;
      const d = defis[Math.floor(Math.random() * defis.length)];
      const { data, error } = await Account.sb.rpc('duel_create', { lng: S.lang, d: d.id });
      if (error || typeof data !== 'string') { b.disabled = false; toast(esc(t('duel.error'))); return; }
      location.hash = '#/duel/' + data;
    };
    return;
  }
  if (!/^[a-f0-9]{6}$/.test(code)) { box.innerHTML = '<div class="well duel-card"><p>' + esc(t('duel.gone')) + '</p>' + newDuelBtn() + '</div>'; return; }

  let st = null;
  let phase = '';
  let offset = 0; // heure du serveur moins heure du navigateur
  let startAt = 0;
  let ed = null;
  let busy = false;
  const opp = () => (st.role === 'host' ? st.guest_pseudo : st.host_pseudo) || '?';
  const stop = () => { stopTimers(); };
  const show = async (p) => {
    if (p === phase) return;
    phase = p;
    if (p === 'gone' || p === 'full') {
      stop();
      box.innerHTML = '<div class="well duel-card"><p>' + esc(t('duel.' + p)) + '</p>' + newDuelBtn() + '</div>';
    } else if (p === 'invite') {
      box.innerHTML = '<div class="well duel-card"><div><h2>' + esc(t('duel.invited', { name: st.host_pseudo })) + '</h2><p>' + esc(t('duel.invited_line')) + '</p></div>' +
        '<button class="btn primary" type="button" id="duel-join">' + esc(t('duel.accept')) + '</button></div>';
      $('#duel-join').onclick = async (ev) => {
        ev.currentTarget.disabled = true;
        const { error } = await Account.sb.rpc('duel_join', { c: code });
        if (error) { phase = ''; toast(esc(t('duel.error'))); }
        tick();
      };
    } else if (p === 'wait') {
      const url = location.href.split('#')[0] + '#/duel/' + code;
      box.innerHTML = '<div class="well duel-card duel-wait"><div><h2>' + esc(t('duel.share')) + '</h2><p>' + esc(t('duel.share_line')) + '</p>' +
        '<p class="duel-link"><input readonly aria-label="' + esc(t('duel.link_label')) + '" value="' + esc(url) + '"><button class="btn small" type="button" id="duel-copy">' + esc(t('duel.copy')) + '</button></p>' +
        '<p class="muted">' + esc(t('duel.waiting')) + '</p></div></div>';
      $('#duel-copy').onclick = async () => {
        try { await navigator.clipboard.writeText(url); toast(esc(t('duel.copied'))); } catch (_) { $('.duel-link input').select(); }
      };
    } else if (p === 'count') {
      box.innerHTML = '<div class="well duel-card duel-count"><p>' + esc(t('duel.vs', { name: opp() })) + '</p><span class="figure" id="duel-n" role="timer"></span></div>';
    } else if (p === 'play') {
      await play();
    } else if (p === 'over') {
      stop();
      const won = st.winner === st.role;
      const time = Number.isFinite(st.winner_ms) ? fmtMs(st.winner_ms) : '';
      box.innerHTML = '<div class="well duel-card duel-end' + (won ? ' won' : '') + '"><div><h2>' + esc(won ? t('duel.won') : t('duel.lost', { name: opp() })) + '</h2>' +
        '<p>' + esc(won ? t('duel.won_line', { time }) : t('duel.lost_line', { time })) + '</p></div>' + newDuelBtn(true) + '</div>';
      if (won) { confetti(); sfx('win'); } else sfx('ko');
    }
  };
  const play = async () => {
    const list = st.lang === S.lang ? defis : ((await getJSON(asset('course/' + st.lang + '/course.json')).catch(() => ({}))).defis || []);
    const d = list.find((x) => x.id === st.defi);
    let src = '';
    try { src = d ? await (await fetch(asset('course/' + st.lang + '/' + d.file), FRESH)).text() : ''; } catch (_) { src = ''; }
    if (!$('#duel-box')) return;
    if (!d || !src) { box.innerHTML = '<div class="well duel-card"><p>' + esc(t('duel.error')) + '</p></div>'; return; }
    const [start, tests] = splitTests(src);
    box.innerHTML = '<div class="duel-play"><div class="page-head duel-head"><h2>' + esc(d.title) + '</h2><p class="lead">' + esc(d.description) + '</p></div>' +
      '<div class="defi-bar"><span class="timer" id="timer" role="timer"></span><span class="duel-vs">' + esc(t('duel.vs', { name: opp() })) + '</span><span class="row" id="duel-bar"></span></div>' +
      '<div class="split"><div id="duel-ed"></div><div class="out" id="duel-out" aria-live="polite">' + esc(t('duel.help')) + '</div></div></div>';
    const out = $('#duel-out');
    const check = async () => {
      if (busy || phase !== 'play') return;
      busy = true;
      out.textContent = t('checking_defi');
      try {
        const mine = splitTests(ed.value())[0];
        if (tamperReason(mine)) { out.textContent = t('site.server_tamper'); return; }
        const r = await execute(mine + '\n' + tests, true);
        if (!testsPassed(r)) { out.innerHTML = runOutputHtml(r); sfx('ko'); return; }
        out.textContent = t('duel.judging');
        const v = await verifyOnServer({ action: 'check', kind: 'duel', id: st.defi, duel: code, code: ed.value() });
        if (v && v.valid) { st.winner = st.role; st.winner_ms = v.ms; show('over'); return; }
        if (v && v.reason === 'over') { tick(); return; }
        out.innerHTML = v ? serverRefusedHtml(v.reason) : '<div class="result warn">' + esc(t('duel.error')) + '</div>';
      } catch (e) {
        out.textContent = e.message;
      } finally {
        busy = false;
      }
    };
    ed = editor(start, check);
    $('textarea', ed).setAttribute('aria-label', t('comm.code_label'));
    $('#duel-ed').appendChild(ed);
    if (tests) $('#duel-ed').appendChild(h('<details class="tests-ro"><summary>' + esc(t('site.tests_locked')) + '</summary><pre class="code"><code>' + highlight(tests) + '</code></pre></details>'));
    const b = h('<button class="btn primary" type="button">' + esc(t('site.check')) + '</button>');
    b.onclick = check;
    $('#duel-bar').append(b);
    sfx('go');
  };
  const tick = async () => {
    const { data, error } = await Account.sb.rpc('duel_state', { c: code });
    if (!$('#duel-box') || error) return;
    const s = Array.isArray(data) ? data[0] : null;
    if (!s) return show('gone');
    offset = Date.parse(s.server_now) - Date.now();
    st = s;
    if (s.winner) return show('over');
    if (!s.role) return show(s.open ? 'invite' : 'full');
    if (!s.started_at) return show(s.role === 'host' ? 'wait' : 'gone');
    startAt = Date.parse(s.started_at) - offset;
    return show(Date.now() < startAt ? 'count' : 'play');
  };
  // le compte à rebours et le chrono, à l'heure du serveur
  timers.push(setInterval(() => {
    if (phase === 'count') {
      const left = Math.ceil((startAt - Date.now()) / 1000);
      const n = $('#duel-n');
      if (n) n.textContent = String(Math.max(left, 0));
      if (left <= 0) show('play');
    } else if (phase === 'play') {
      const el = $('#timer');
      if (el) el.textContent = fmtMs(Math.max(0, Date.now() - startAt));
    }
  }, 250));
  timers.push(setInterval(tick, 2000));
  tick();
}
function newDuelBtn(again) {
  return '<a class="btn' + (again ? ' primary' : '') + '" href="#/duel">' + esc(t(again ? 'duel.again' : 'duel.create')) + '</a>';
}

// ------------------------------------------------------------------ admin

/**
 * Page d'admin (#/admin) : les chiffres du site, la relecture des défis proposés et la gestion des comptes.
 * Le site ne décide rien : chaque appel passe par une fonction admin_* de la base, qui refuse tout compte absent de la
 * table « admins » (supabase/schema.sql). Pour les autres, la page dit seulement qu'elle n'existe pas.
 */
let adminCache = { user: null, ok: false };
async function isAdmin() {
  if (!accountEnabled() || !Account.sb) return false;
  if (Account.ready) await Account.ready;
  if (!Account.user) return false;
  if (adminCache.user === Account.user.id) return adminCache.ok;
  const { data } = await Account.sb.rpc('is_admin');
  adminCache = { user: Account.user.id, ok: data === true };
  return adminCache.ok;
}

function admDate(d) {
  return d ? new Date(d).toLocaleDateString(S.lang === 'fr' ? 'fr-FR' : 'en-GB', { day: 'numeric', month: 'short', year: 'numeric' }) : '—';
}

/**
 * « Corriger avec l'IA » : l'appel part du navigateur, directement chez le fournisseur choisi, avec la clé tapée sur la
 * page. Rien ne passe par Supabase : la clé reste dans cet onglet (sessionStorage) et disparaît quand on le ferme.
 */
const AI_PROVIDERS = {
  claude: { label: 'Claude', model: 'claude-opus-5-5' },
  openai: { label: 'ChatGPT', model: 'gpt-5' },
  gemini: { label: 'Gemini', model: 'gemini-2.5-pro' },
};
const AI_PROMPT = `Tu relis un défi de programmation Rust proposé par un joueur de Rouille Academy, un site qui apprend Rust aux débutants. Corrige-le et mets-le au propre, sans changer l'idée de l'exercice.

Renvoie UNIQUEMENT un objet JSON (aucun texte autour, pas de bloc \`\`\`), avec ces clés :
- "title" : 3 à 60 caractères, clair et court.
- "description" : la consigne, 10 à 600 caractères, en phrases simples, avec un exemple d'entrée et de sortie.
- "starter" : le code de départ que le joueur complète. Chaque fonction à écrire a un commentaire /// qui dit ce qu'elle fait, garde sa signature, et son corps vaut todo!(). Il compile tel quel. Pas de mod tests ici, pas de fn main (le site l'ajoute).
- "tests" : un module #[cfg(test)] mod tests { use super::*; ... } avec au moins 3 fonctions #[test], dont des cas limites (vide, zéro, négatif…), et des messages d'échec utiles.
- "solution" : le code de départ avec les corps remplis, idiomatique et lisible pour un débutant, sans mod tests.
- "notes" : 1 à 3 phrases sur ce que tu as corrigé.

Règles : uniquement la bibliothèque standard ; jamais unsafe, std::process, std::fs, std::net, std::env, include!, include_str!, extern, ni rien qui lit des fichiers ou le réseau. La solution doit passer tous les tests et le code de départ doit les faire échouer. Écris les noms, les commentaires et les messages dans la langue du défi : {lang}.

Le défi proposé :
{defi}`;

function aiSettings() {
  const s = local.get('admin_ai', {});
  const provider = AI_PROVIDERS[s.provider] ? s.provider : 'claude';
  return { provider, model: s.models && s.models[provider] ? s.models[provider] : AI_PROVIDERS[provider].model, prompt: typeof s.prompt === 'string' && s.prompt.trim() ? s.prompt : AI_PROMPT, models: s.models || {} };
}
function aiKey(provider) {
  try { return sessionStorage.getItem('rouille.ai_key.' + provider) || ''; } catch (_) { return ''; }
}
function aiSetKey(provider, key) {
  try { key ? sessionStorage.setItem('rouille.ai_key.' + provider, key) : sessionStorage.removeItem('rouille.ai_key.' + provider); } catch (_) { /* onglet privé */ }
}

async function aiAsk(prompt) {
  const { provider, model } = aiSettings();
  const key = aiKey(provider);
  if (!key) throw new Error(t('adm.ai.no_key'));
  const send = async (url, headers, body) => {
    const res = await fetch(url, { method: 'POST', headers: { 'content-type': 'application/json', ...headers }, body: JSON.stringify(body) });
    const data = await res.json().catch(() => ({}));
    if (!res.ok) throw new Error((data.error && (data.error.message || data.error)) || 'HTTP ' + res.status);
    return data;
  };
  if (provider === 'claude') {
    // repli côté serveur si le modèle refuse (seulement sur les modèles qui l'acceptent)
    const fallback = /^claude-(fable-5|opus-5|sonnet-5-5)/.test(model);
    const data = await send('https://api.anthropic.com/v1/messages', {
      'x-api-key': key, 'anthropic-version': '2023-06-01', 'anthropic-dangerous-direct-browser-access': 'true',
      ...(fallback ? { 'anthropic-beta': 'server-side-fallback-2026-07-01' } : {}),
    }, { model, max_tokens: 16000, messages: [{ role: 'user', content: prompt }], ...(fallback ? { fallbacks: 'default' } : {}) });
    if (data.stop_reason === 'refusal') throw new Error(t('adm.ai.refused'));
    return (data.content || []).filter((b) => b.type === 'text').map((b) => b.text).join('');
  }
  if (provider === 'openai') {
    const data = await send('https://api.openai.com/v1/chat/completions', { authorization: 'Bearer ' + key },
      { model, messages: [{ role: 'user', content: prompt }], response_format: { type: 'json_object' } });
    return (((data.choices || [])[0] || {}).message || {}).content || '';
  }
  const data = await send('https://generativelanguage.googleapis.com/v1beta/models/' + encodeURIComponent(model) + ':generateContent', { 'x-goog-api-key': key },
    { contents: [{ parts: [{ text: prompt }] }], generationConfig: { responseMimeType: 'application/json' } });
  return ((((data.candidates || [])[0] || {}).content || {}).parts || []).map((p) => p.text || '').join('');
}

/** La réponse de l'IA : le premier objet JSON trouvé, avec des champs texte. */
function aiParse(text) {
  const s = String(text || '');
  const a = s.indexOf('{'), b = s.lastIndexOf('}');
  if (a < 0 || b <= a) throw new Error(t('adm.ai.bad_json'));
  const o = JSON.parse(s.slice(a, b + 1));
  const out = {};
  for (const k of ['title', 'description', 'starter', 'tests', 'solution', 'notes']) out[k] = typeof o[k] === 'string' ? o[k].replace(/\r/g, '') : '';
  if (!out.starter || !out.tests || !out.solution) throw new Error(t('adm.ai.bad_json'));
  return out;
}

/** Comme la fonction verify : un fn main() vide si le code n'en a pas (le Playground compile un binaire). */
function withMain(src) {
  return /\bfn\s+main\s*\(/.test(src) ? src : String(src).replace(/\s+$/, '') + '\n\nfn main() {}\n';
}

async function pageAdmin() {
  app.innerHTML = loadingHtml();
  // GitHub Pages ne permet pas d'interdire l'affichage dans un cadre (frame-ancestors) : la page d'admin refuse d'elle-même
  if (window.top !== window.self || !(await isAdmin())) {
    app.innerHTML = '<div class="container page">' + pageHead(t('adm.no_title'), esc(t('adm.no_lead'))) + '</div>';
    return;
  }
  const ai = aiSettings();
  app.innerHTML = '<div class="container page adm">' + pageHead(t('adm.title'), esc(t('adm.lead'))) +
    '<ul class="adm-figs" id="adm-figs"></ul>' +
    '<section class="adm-sec" aria-labelledby="adm-r-h"><div class="head"><h2 id="adm-r-h">' + esc(t('adm.reports')) + '</h2></div>' +
    '<p class="muted">' + esc(t('adm.reports_lead')) + '</p><ol class="adm-reports" id="adm-reports"></ol></section>' +
    '<section class="adm-sec" aria-labelledby="adm-p-h"><div class="head"><h2 id="adm-p-h">' + esc(t('adm.proposals')) + '</h2></div>' +
    '<details class="well adm-ai"><summary>' + esc(t('adm.ai.settings')) + '</summary><form class="adm-ai-form" novalidate>' +
    '<p class="muted">' + esc(t('adm.ai.privacy')) + '</p>' +
    '<div class="adm-ai-row"><label class="field"><span>' + esc(t('adm.ai.provider')) + '</span><select name="provider">' +
    Object.entries(AI_PROVIDERS).map(([id, p]) => '<option value="' + id + '"' + (id === ai.provider ? ' selected' : '') + '>' + esc(p.label) + '</option>').join('') + '</select></label>' +
    '<label class="field"><span>' + esc(t('adm.ai.model')) + '</span><input name="model" value="' + esc(ai.model) + '" autocomplete="off" spellcheck="false"></label>' +
    '<label class="field"><span>' + esc(t('adm.ai.key')) + '</span><input name="key" type="password" value="' + esc(aiKey(ai.provider)) + '" autocomplete="off" spellcheck="false"></label></div>' +
    '<label class="field"><span>' + esc(t('adm.ai.prompt')) + '</span><textarea name="prompt" class="adm-code" rows="10" spellcheck="false">' + esc(ai.prompt) + '</textarea></label>' +
    '<p class="row"><button type="button" class="btn small" id="ai-reset">' + esc(t('adm.ai.reset')) + '</button></p></form></details>' +
    '<div class="row adm-filter" role="group" aria-label="' + esc(t('adm.filter')) + '">' +
    ['pending', 'approved', 'rejected', ''].map((s) => '<button type="button" class="btn small" data-st="' + s + '" aria-pressed="' + (s === 'pending') + '">' + esc(t('adm.st.' + (s || 'all'))) + '</button>').join('') +
    '</div><ol class="adm-props" id="adm-props"></ol></section>' +
    '<section class="adm-sec" aria-labelledby="adm-a-h"><div class="head"><h2 id="adm-a-h">' + esc(t('adm.accounts')) + '</h2></div>' +
    '<input class="search" id="adm-q" type="search" aria-label="' + esc(t('adm.search')) + '" placeholder="' + esc(t('adm.search')) + '">' +
    '<div class="adm-scroll"><table class="adm-table"><thead><tr>' +
    ['pseudo', 'email', 'via', 'created', 'seen', 'xp', 'wins', 'state', 'actions'].map((c) => '<th scope="col">' + esc(t('adm.col.' + c)) + '</th>').join('') +
    '</tr></thead><tbody id="adm-accounts"></tbody></table></div></section>' +
    '<p class="adm-msg" id="adm-msg" role="status" aria-live="polite"></p></div>';

  const msg = (text, bad) => { const m = $('#adm-msg'); if (m) { m.textContent = text; m.classList.toggle('bad', !!bad); } if (text) toast(esc(text)); };
  const call = async (fn, args) => {
    const { error } = await Account.sb.rpc(fn, args);
    if (error) { msg(t('adm.failed', { err: error.message }), true); return false; }
    return true;
  };

  // réglages de l'IA : fournisseur, modèle et consigne gardés sur cet appareil ; la clé seulement dans l'onglet
  const aiForm = $('.adm-ai-form');
  const saveAi = () => {
    const s = aiSettings();
    const provider = aiForm.provider.value;
    s.models[provider] = aiForm.model.value.trim();
    local.set('admin_ai', { provider, models: s.models, prompt: aiForm.prompt.value === AI_PROMPT ? '' : aiForm.prompt.value });
    aiSetKey(provider, aiForm.key.value.trim());
  };
  aiForm.provider.addEventListener('change', () => {
    const p = aiForm.provider.value;
    const s = aiSettings();
    aiForm.model.value = s.models[p] || AI_PROVIDERS[p].model;
    aiForm.key.value = aiKey(p);
    saveAi();
  });
  aiForm.addEventListener('input', (ev) => { if (ev.target.name !== 'provider') saveAi(); });
  $('#ai-reset').addEventListener('click', () => { aiForm.prompt.value = AI_PROMPT; saveAi(); });

  const figs = async () => {
    const { data } = await Account.sb.rpc('admin_overview');
    const o = Array.isArray(data) ? data[0] : data;
    const box = $('#adm-figs');
    if (!box || !o) return;
    box.innerHTML = ['accounts', 'active_7d', 'in_ranking', 'validations_7d', 'proposals_pending', 'reports_open', 'push_subs', 'banned'].map((k) =>
      '<li class="well"><span class="figure">' + Number(o[k] || 0) + '</span><small>' + esc(t('adm.fig.' + k)) + '</small></li>').join('');
  };

  // signalements : retirer le défi (il repasse en « refusé », l'auteur le voit) ou classer sans suite
  const reports = async () => {
    const box = $('#adm-reports');
    if (!box) return;
    const { data, error } = await Account.sb.rpc('admin_reports');
    if (!$('#adm-reports')) return;
    if (error) { box.innerHTML = '<li class="muted">' + esc(t('adm.failed', { err: error.message })) + '</li>'; return; }
    const byDefi = new Map();
    for (const r of data || []) {
      if (!byDefi.has(r.defi_id)) byDefi.set(r.defi_id, { title: r.title, status: r.status, list: [] });
      byDefi.get(r.defi_id).list.push(r);
    }
    box.innerHTML = !byDefi.size ? '<li class="muted">' + esc(t('adm.reports_none')) + '</li>' : [...byDefi].map(([id, d]) =>
      '<li class="well adm-report" data-id="' + Number(id) + '"><div class="adm-prop-head"><h3>' + esc(t('comm.num', { n: id })) + ' ' + esc(d.title) + '</h3>' +
      '<span class="tag comm-status ' + esc(d.status) + '">' + esc(t('comm.status.' + d.status)) + '</span></div>' +
      '<ul class="adm-report-list">' + d.list.map((r) => '<li><b>' + esc(r.reporter || '—') + '</b> <small class="muted">' + esc(admDate(r.at)) + '</small><p>' + esc(r.reason) + '</p></li>').join('') + '</ul>' +
      '<p class="row"><a class="btn small" href="#/communaute/' + Number(id) + '" target="_blank" rel="noopener">' + esc(t('adm.r.see')) + '</a>' +
      (d.status === 'approved' ? '<button type="button" class="btn small" data-ract="remove">' + esc(t('adm.r.remove')) + '</button>' : '') +
      '<button type="button" class="btn small" data-ract="done">' + esc(t('adm.r.done')) + '</button></p></li>').join('');
  };
  $('#adm-reports').addEventListener('click', async (ev) => {
    const b = ev.target.closest('[data-ract]');
    if (!b) return;
    const id = Number(b.closest('[data-id]').dataset.id);
    b.disabled = true;
    if (b.dataset.ract === 'remove' && !confirm(t('adm.r.remove_confirm'))) { b.disabled = false; return; }
    const ok = b.dataset.ract === 'remove'
      ? (await call('admin_proposal', { pid: id, act: 'rejected', new_title: null, new_description: null, new_starter: null, new_tests: null, new_solution: null })) && (await call('admin_reports_done', { pid: id }))
      : await call('admin_reports_done', { pid: id });
    if (ok) {
      msg(t(b.dataset.ract === 'remove' ? 'adm.r.removed' : 'adm.r.closed'));
      communityCache = {};
      reports();
      props();
      figs();
    } else b.disabled = false;
  });

  let st = 'pending';
  let rows = [];
  const props = async () => {
    const box = $('#adm-props');
    if (!box) return;
    box.innerHTML = '<li class="muted">' + esc(t('site.loading')) + '</li>';
    const { data, error } = await Account.sb.rpc('admin_proposals', { st });
    if (!$('#adm-props')) return;
    if (error) { box.innerHTML = '<li class="muted">' + esc(t('adm.failed', { err: error.message })) + '</li>'; return; }
    rows = data || [];
    box.innerHTML = !rows.length ? '<li class="muted">' + esc(t('adm.none')) + '</li>' : rows.map((p) => {
      const code = (label, src) => '<details><summary>' + esc(label) + '</summary><pre class="code"><code>' + highlight(src) + '</code></pre></details>';
      const act = (a, cls) => '<button type="button" class="btn small' + (cls ? ' ' + cls : '') + '" data-act="' + a + '">' + esc(t('adm.p.' + a)) + '</button>';
      const area = (name, rows_, val, mono) => '<label class="field"><span>' + esc(t('adm.f.' + name)) + '</span><textarea name="' + name + '" rows="' + rows_ + '"' + (mono ? ' class="adm-code" spellcheck="false"' : '') + '>' + esc(val) + '</textarea></label>';
      return '<li class="well adm-prop" data-id="' + p.id + '"><div class="adm-prop-head"><h3>' + esc(t('comm.num', { n: p.id })) + ' ' + esc(p.title) + '</h3>' +
        '<span class="tag comm-status ' + esc(p.status) + '">' + esc(t('comm.status.' + p.status)) + '</span><span class="tag">' + esc(p.lang) + '</span></div>' +
        '<p class="muted">' + esc(t('adm.by', { name: p.pseudo || '—', date: admDate(p.created_at) })) + '</p><p>' + esc(p.description) + '</p>' +
        code(t('comm.f_code'), p.starter) + code(t('adm.tests'), p.tests) + code(t('comm.f_solution'), p.solution) +
        '<form class="adm-edit propose" hidden novalidate>' +
        '<label class="field"><span>' + esc(t('adm.f.title')) + '</span><input name="title" minlength="3" maxlength="60" value="' + esc(p.title) + '"></label>' +
        area('description', 3, p.description) + area('starter', 10, p.starter, true) + area('tests', 10, p.tests, true) + area('solution', 10, p.solution, true) +
        '<div class="adm-ai-out" aria-live="polite"></div>' +
        '<p class="row"><button class="btn small primary" type="submit">' + esc(t('adm.save')) + '</button>' +
        '<button class="btn small" type="button" data-act="check">' + esc(t('adm.p.check')) + '</button></p></form>' +
        '<div class="row adm-actions">' + (p.status !== 'approved' ? act('approved', 'primary') : '') + (p.status !== 'rejected' ? act('rejected') : '') +
        (p.status !== 'pending' ? act('pending') : '') + act('edit') + act('ai') + act('delete', 'danger') + '</div></li>';
    }).join('');
  };

  const accounts = async () => {
    const box = $('#adm-accounts');
    if (!box) return;
    const q = ($('#adm-q') || {}).value || '';
    const { data, error } = await Account.sb.rpc('admin_accounts', { q, lim: 200 });
    if (!$('#adm-accounts')) return;
    if (error) { box.innerHTML = '<tr><td colspan="9">' + esc(t('adm.failed', { err: error.message })) + '</td></tr>'; return; }
    const now = Date.now();
    box.innerHTML = !data.length ? '<tr><td colspan="9" class="muted">' + esc(t('adm.none')) + '</td></tr>' : data.map((u, i) => {
      const banned = u.banned_until && new Date(u.banned_until).getTime() > now;
      const tags = (u.is_admin ? '<span class="tag ok">' + esc(t('adm.tag.admin')) + '</span>' : '') +
        (u.in_ranking ? '<span class="tag">' + esc(t('adm.tag.ranking')) + '</span>' : '') +
        (banned ? '<span class="tag bad">' + esc(t('adm.tag.banned', { date: admDate(u.banned_until) })) + '</span>' : '');
      const b = (a, cls) => '<button type="button" class="btn small' + (cls ? ' ' + cls : '') + '" data-uid="' + esc(u.user_id) + '" data-pseudo="' + esc(u.pseudo || '') + '" data-act="' + a + '">' + esc(t('adm.a.' + a)) + '</button>';
      // menu flottant (popover) : il s'affiche par-dessus le tableau sans pousser les lignes ni élargir la colonne
      const actions = u.is_admin ? '<span class="muted">—</span>' : '<button type="button" class="btn small adm-menu-btn" popovertarget="adm-m' + i + '" aria-haspopup="menu">' + esc(t('adm.manage')) + '</button>' +
        '<div class="adm-menu-list" id="adm-m' + i + '" popover>' +
        b(u.in_ranking ? 'ranking_off' : 'ranking_on') + b('rename') + b('reset_xp') + (banned ? b('unban') : b('ban')) + b('delete', 'danger') + '</div>';
      return '<tr><th scope="row">' + esc(u.pseudo || '—') + '</th><td class="adm-email">' + esc(u.email || '—') + '</td><td>' + esc(u.providers || '—') + '</td>' +
        '<td>' + admDate(u.created_at) + '</td><td>' + admDate(u.last_seen) + '</td><td class="num">' + Number(u.xp || 0) + '</td><td class="num">' + Number(u.validations || 0) + '</td>' +
        '<td><span class="adm-tags">' + tags + '</span></td><td>' + actions + '</td></tr>';
    }).join('');
  };

  app.querySelectorAll('[data-st]').forEach((btn) => btn.addEventListener('click', () => {
    st = btn.dataset.st;
    app.querySelectorAll('[data-st]').forEach((x) => x.setAttribute('aria-pressed', String(x === btn)));
    props();
  }));

  // la solution doit passer les tests, le code de départ non (comme la fonction verify), sur le Playground
  const check = async (f) => {
    const out = $('.adm-ai-out', f);
    const starter = withMain(f.starter.value), solution = withMain(f.solution.value), tests = f.tests.value;
    const bad = tamperReason(starter) || tamperReason(solution) || tamperReason(tests.replace(/\bmod\s+tests\b/, 'mod t'));
    if (bad) { out.innerHTML = '<div class="result warn">' + esc(bad) + '</div>'; return false; }
    out.innerHTML = '<p class="muted">' + esc(t('adm.checking')) + '</p>';
    const ok = (r) => r.status === 'success' && !/FAILED|panicked/.test(r.output) && /test result: ok\. [1-9]\d* passed/.test(r.output);
    try {
      const rs = await execute(solution + '\n' + tests, true);
      if (!ok(rs)) { out.innerHTML = '<div class="result warn">' + esc(t('comm.r.solution_fails')) + '</div><pre class="code"><code>' + esc(rs.output.slice(0, 4000)) + '</code></pre>'; return false; }
      const rd = await execute(starter + '\n' + tests, true);
      if (ok(rd)) { out.innerHTML = '<div class="result warn">' + esc(t('comm.r.starter_passes')) + '</div>'; return false; }
      out.innerHTML = '<div class="result ok">' + esc(t('adm.check_ok')) + '</div>';
      return true;
    } catch (e) {
      out.innerHTML = '<div class="result warn">' + esc(e.message) + '</div>';
      return false;
    }
  };

  $('#adm-props').addEventListener('click', async (ev) => {
    const btn = ev.target.closest('[data-act]');
    if (!btn) return;
    const li = btn.closest('li');
    const id = Number(li.dataset.id);
    const f = $('.adm-edit', li);
    const a = btn.dataset.act;
    if (a === 'edit') {
      f.hidden = !f.hidden;
      if (!f.hidden) f.title.focus();
      return;
    }
    if (a === 'check') {
      btn.disabled = true;
      await check(f);
      btn.disabled = false;
      return;
    }
    if (a === 'ai') {
      f.hidden = false;
      const out = $('.adm-ai-out', f);
      btn.disabled = true;
      out.innerHTML = '<p class="muted">' + esc(t('adm.ai.working', { name: AI_PROVIDERS[aiSettings().provider].label })) + '</p>';
      try {
        const p = rows.find((r) => r.id === id);
        const defi = JSON.stringify({ title: f.title.value, description: f.description.value, starter: f.starter.value, tests: f.tests.value, solution: f.solution.value }, null, 2);
        const prompt = aiSettings().prompt.replace('{lang}', p && p.lang === 'en' ? 'anglais (English)' : 'français').replace('{defi}', defi);
        const r = aiParse(await aiAsk(prompt));
        if (r.title) f.title.value = r.title.slice(0, 60);
        if (r.description) f.description.value = r.description.slice(0, 600);
        f.starter.value = r.starter;
        f.tests.value = r.tests;
        f.solution.value = r.solution;
        out.innerHTML = '<div class="result ok">' + esc(t('adm.ai.done')) + (r.notes ? '<p>' + esc(r.notes) + '</p>' : '') + '</div>';
        await check(f);
      } catch (e) {
        out.innerHTML = '<div class="result warn">' + esc(t('adm.ai.failed', { err: e.message })) + '</div>';
      }
      btn.disabled = false;
      return;
    }
    if (a === 'delete' && !confirm(t('adm.confirm_delete_p'))) return;
    btn.disabled = true;
    if (await call('admin_proposal', { pid: id, act: a, new_title: null, new_description: null, new_starter: null, new_tests: null, new_solution: null })) {
      msg(t('adm.done'));
      communityCache = {};
      props();
      figs();
    } else btn.disabled = false;
  });
  $('#adm-props').addEventListener('submit', async (ev) => {
    ev.preventDefault();
    const f = ev.target;
    const id = Number(f.closest('li').dataset.id);
    const title = f.title.value.trim(), description = f.description.value.trim();
    if (title.length < 3 || title.length > 60 || description.length < 10 || description.length > 600) { msg(t('comm.r.fields'), true); return; }
    if (!/#\[test\]/.test(f.tests.value) || !/\bmod\s+tests\b/.test(f.tests.value)) { msg(t('comm.r.no_tests'), true); return; }
    if (await call('admin_proposal', { pid: id, act: 'edit', new_title: title, new_description: description,
      new_starter: withMain(f.starter.value), new_tests: f.tests.value, new_solution: withMain(f.solution.value) })) {
      msg(t('adm.done'));
      communityCache = {};
      props();
    }
  });

  $('#adm-accounts').addEventListener('click', async (ev) => {
    const btn = ev.target.closest('[data-act]');
    if (!btn) return;
    const a = btn.dataset.act;
    const who = btn.dataset.pseudo || '—';
    let arg = null;
    if (a === 'rename') {
      arg = prompt(t('adm.rename_prompt', { name: who }), btn.dataset.pseudo || '');
      if (arg === null) return;
      if (!PSEUDO.test(arg.trim())) { msg(t('adm.bad_pseudo'), true); return; }
      arg = arg.trim();
    } else if (a === 'ban') {
      arg = prompt(t('adm.ban_prompt', { name: who }), '7');
      if (arg === null) return;
      if (!/^\d{1,5}$/.test(arg.trim())) { msg(t('adm.bad_days'), true); return; }
      arg = arg.trim();
    } else if (a === 'reset_xp' && !confirm(t('adm.confirm_reset', { name: who }))) return;
    else if (a === 'delete' && prompt(t('adm.confirm_delete_a', { name: who })) !== who) return;
    btn.disabled = true;
    if (await call('admin_account', { uid: btn.dataset.uid, act: a, arg })) {
      msg(t('adm.done'));
      accounts();
      figs();
    } else btn.disabled = false;
  });

  // le menu s'ouvre sous son bouton, aligné à droite (et au-dessus s'il manque de place en bas)
  // caché le temps de le mesurer, pour qu'il n'apparaisse pas un instant au mauvais endroit
  $('#adm-accounts').addEventListener('beforetoggle', (ev) => {
    if (ev.target.classList && ev.target.classList.contains('adm-menu-list') && ev.newState === 'open') ev.target.classList.add('placing');
  }, true);
  $('#adm-accounts').addEventListener('toggle', (ev) => {
    const list = ev.target;
    if (!list.classList || !list.classList.contains('adm-menu-list') || ev.newState !== 'open') return;
    const btn = $('[popovertarget="' + list.id + '"]', app);
    if (!btn) return;
    const r = btn.getBoundingClientRect();
    const gap = 6;
    const below = r.bottom + gap + list.offsetHeight <= window.innerHeight;
    list.style.top = (below ? r.bottom + gap : Math.max(gap, r.top - gap - list.offsetHeight)) + 'px';
    list.style.left = Math.max(gap, r.right - list.offsetWidth) + 'px';
    list.classList.remove('placing');
  }, true);
  // fixé à l'écran : on le ferme quand la page défile plutôt que de le laisser flotter ailleurs
  const closeMenus = () => document.querySelectorAll('.adm-menu-list').forEach((m) => { try { if (m.matches(':popover-open')) m.hidePopover(); } catch (_) { /* navigateur sans popover */ } });
  window.addEventListener('scroll', closeMenus, { passive: true });
  window.addEventListener('hashchange', () => window.removeEventListener('scroll', closeMenus), { once: true });

  let qTimer = 0;
  $('#adm-q').addEventListener('input', () => { clearTimeout(qTimer); qTimer = setTimeout(accounts, 300); });

  figs();
  reports();
  props();
  accounts();
}

boot().catch((e) => {
  app.innerHTML = '<div class="container page"><p class="well banner">' + esc(e.message) + '</p></div>';
});
