// Rouille Academy : vérification des réussites côté serveur (Supabase Edge Function « verify »).
//
// Le classement ne fait pas confiance au navigateur : c'est cette fonction qui reprend le code du joueur,
// y recolle les tests officiels (lus sur le site publié, jamais envoyés par le navigateur), le fait
// compiler et tester par le Playground Rust, et n'enregistre la réussite que si tout passe.
// Les temps des défis et du Bug du jour sont mesurés ici, à la milliseconde, entre « start » et « check ».
// L'XP du classement est ensuite recalculée par la base (voir supabase/schema.sql).
//
// Déploiement : docs/COMPTES.md, « Classement vérifié ».

import { createClient } from 'npm:@supabase/supabase-js@2';

// @ts-ignore Deno n'existe pas pendant les tests (site/test/verify.js)
const env = (k: string): string | undefined => (typeof Deno !== 'undefined' ? Deno.env.get(k) : undefined);
const SITE = (env('SITE_URL') || 'https://mathildeuh.github.io/rouille-academy/').replace(/\/?$/, '/');
const ORIGINS = (env('ALLOWED_ORIGINS') || new URL(SITE).origin).split(',').map((s) => s.trim()).filter(Boolean);
const PER_MINUTE = 30;
const MAX_CODE = 100_000;
const LANGS = ['fr', 'en'];

// ------------------------------------------------------------------ règles (les mêmes que le site)

type Exercise = { id: string; file: string; difficulty?: number; kind?: string; package?: string; tests?: string[] };
type Defi = { id: string; file: string; time: number; difficulty?: number };
type Bug = { id: string; file: string };
type Course = { chapters: { exercises?: Exercise[] }[]; defis?: Defi[]; bugs?: Bug[] };

const TEST_MARK = /^#\[cfg\(test\)\]/m;

/** Sépare le code à écrire des tests (à partir de `#[cfg(test)]`). */
export function splitTests(code: string): [string, string] {
  const m = TEST_MARK.exec(code);
  return m ? [code.slice(0, m.index).replace(/\s+$/, '') + '\n', code.slice(m.index)] : [code, ''];
}

/**
 * Ce qui permettrait de contourner les tests : redéfinir ou renommer assert! (y compris `r#assert_eq` ou un nom
 * passé à une macro), ajouter des attributs de crate, remplacer le module de tests, ou sortir du banc de test
 * (process::exit, écrire un faux résumé sur stdout, fichiers, unsafe…). Aucune solution du cours n'en a besoin.
 */
export function tamperReason(code: string): string {
  if (/macro_rules\s*!\s*(assert\w*|debug_assert\w*|panic|unreachable|todo|unimplemented)\b/.test(code)) return 'macro';
  if (/\b(assert\w*|debug_assert\w*)\b(?!\s*!)/.test(code)) return 'macro';
  if (/\b(exit|abort|process|stdout|stderr|Stdout|Stderr|unsafe|extern|backtrace|Backtrace)\b|\bstd\s*::\s*(fs|env|os|net)\b|\b(include_str|include_bytes|include|env|option_env|file|asm|global_asm)\s*!|#\s*\[\s*(no_mangle|export_name|link_section|used)\b/.test(code)) return 'escape';
  if (/#!\s*\[/.test(code)) return 'attr';
  if (/\bmod\s+(tests|etape\d+)\b/.test(code)) return 'mod';
  return '';
}

/** Les exercices du chapitre « tests » laissent écrire ses propres tests : tout le fichier est au joueur. */
export function isLocked(file: string): boolean {
  return !/\/\d+_tests\//.test(file);
}

/** Tests cumulés d'une étape de projet, chacun dans un module `etapeN` où `<projet>::` devient `super::`. */
export function stepModules(pkg: string, files: [string, string][]): string {
  const crate = new RegExp('\\b' + pkg + '::', 'g');
  return files.map(([name, src]) =>
    '#[cfg(test)]\nmod ' + name + ' {\n#![allow(unused_imports)]\nuse super::*;\n' + src.replace(crate, 'super::') + '\n}').join('\n\n') + '\n';
}

/** XP d'un exercice : barème fixe, réduit si le joueur dit avoir pris l'indice ou vu la solution (jamais augmenté). */
export function exerciseXp(difficulty: number | undefined, hint: boolean, solution: boolean): number {
  const base = (difficulty || 1) * 10;
  return solution ? 2 : hint ? Math.floor((base * 3) / 4) : base;
}

/**
 * Temps plancher d'un défi : un douzième du temps imparti, 15 s au moins. Plus vite, c'est un copier-coller
 * (les solutions sont publiques) : la réussite compte, mais comme hors temps et sans record.
 */
export function defiFloorMs(d: Defi): number {
  return Math.max(15_000, Math.round((d.time * 1000) / 12));
}

/** XP d'un défi : selon le temps mesuré par le serveur (sans départ enregistré, ou sous le plancher, il compte comme hors temps). */
export function defiXp(d: Defi, ms: number | null): number {
  return (d.difficulty || 1) * (ms !== null && ms >= defiFloorMs(d) && ms <= d.time * 1000 ? 15 : 5);
}

// Bug du jour : le même tirage que le site (site/app.js, bugOrder et bugDayNumber ; site/test/verify.js vérifie).
const BUG_EPOCH = Date.UTC(2026, 11, 1);
export const BUG_LIMIT_MS = 300_000 + 30_000; // cinq minutes, plus une marge pour le réseau
/** XP du classement : 20 pour un bug réparé, 30 en moins d'une minute ; 15 par semaine de golf. */
export function bugXp(ms: number): number {
  return ms <= 60000 ? 30 : 20;
}
export const GOLF_XP = 15;

/** Ordre de tirage des bugs : un mélange à graine fixe, toujours le même. */
export function bugOrder(len: number): number[] {
  let x = 20261201;
  const rnd = () => { x = (x + 0x6d2b79f5) | 0; let r = Math.imul(x ^ (x >>> 15), 1 | x); r = (r + Math.imul(r ^ (r >>> 7), 61 | r)) ^ r; return ((r ^ (r >>> 14)) >>> 0) / 4294967296; };
  const order = Array.from({ length: len }, (_, i) => i);
  for (let i = order.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [order[i], order[j]] = [order[j], order[i]]; }
  return order;
}

/** Numéro du bug d'un jour (AAAA-MM-JJ) : 1 le 1er décembre 2026. */
export function bugDayNumber(day: string): number {
  const [y, m, d] = day.split('-').map(Number);
  return Math.max(1, Math.floor((Date.UTC(y, m - 1, d) - BUG_EPOCH) / 864e5) + 1);
}

/**
 * Le bug d'un jour, si ce jour est plausible pour la personne : le jour local du navigateur, donc à un jour
 * au plus de la date UTC du serveur (fuseaux horaires). Sinon null.
 */
export function bugForDay(day: string, list: Bug[], now: number): Bug | null {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(day) || !list.length) return null;
  const [y, m, d] = day.split('-').map(Number);
  const at = Date.UTC(y, m - 1, d);
  const t = new Date(now);
  if (Number.isNaN(at) || Math.abs(at - Date.UTC(t.getUTCFullYear(), t.getUTCMonth(), t.getUTCDate())) > 864e5) return null;
  return list[bugOrder(list.length)[(bugDayNumber(day) - 1) % list.length]];
}

// Golf Rust : les mêmes règles que le site (site/app.js ; site/test/verify.js compare).
const GOLF_EPOCH = Date.UTC(2026, 10, 30); // lundi : semaine n° 1
export const GOLF_RULES = ['short', 'no_clone', 'no_unwrap', 'no_for'];
/** Numéro de la semaine de golf d'un jour (AAAA-MM-JJ), du lundi au dimanche. */
export function golfWeek(day: string): number {
  const [y, m, d] = day.split('-').map(Number);
  return Math.max(1, Math.floor((Date.UTC(y, m - 1, d) - GOLF_EPOCH) / (7 * 864e5)) + 1);
}
/** Le code compté : sans les commentaires de ligne ni les espaces. */
export function golfStrip(code: string): string {
  return String(code).replace(/\/\/[^\n]*/g, '');
}
export function golfScore(code: string): number {
  return golfStrip(code).replace(/\s+/g, '').length;
}
/** La contrainte de la semaine est-elle enfreinte ? Renvoie le mot fautif, sinon ''. */
export function golfBroken(code: string, rule: string): string {
  const c = golfStrip(code);
  const m = rule === 'no_clone' ? /\b(clone|to_owned|cloned)\b/.exec(c)
    : rule === 'no_unwrap' ? /\b(unwrap|expect)\b/.exec(c)
      : rule === 'no_for' ? /\bfor\s+(?:\w+|\([^)]*\)|_)\s+in\b/.exec(c) : null;
  return m ? m[0] : '';
}

/** La semaine de golf demandée est-elle plausible (fuseaux horaires : ±14 h autour de maintenant) ? */
export function golfWeekOk(week: number, now: number): boolean {
  const day = (ms: number) => new Date(ms).toISOString().slice(0, 10);
  return [now - 14 * 3_600_000, now, now + 14 * 3_600_000].some((ms) => golfWeek(day(ms)) === week);
}

/** Sortie du Playground : tous les tests passent, et il y en a au moins un. */
export function testsPassed(r: { success?: boolean; stdout?: string; stderr?: string }): boolean {
  const out = (r.stdout || '') + '\n' + (r.stderr || '');
  return !!r.success && !/FAILED|panicked/.test(out) && /test result: ok\. [1-9]\d* passed/.test(out);
}

// ------------------------------------------------------------------ accès au site publié et au Playground

const cache = new Map<string, { at: number; text: string }>();
async function siteText(path: string): Promise<string | null> {
  const hit = cache.get(path);
  if (hit && Date.now() - hit.at < 10 * 60_000) return hit.text;
  const r = await fetch(SITE + path, { signal: AbortSignal.timeout(10_000) });
  if (!r.ok) return null;
  const text = await r.text();
  cache.set(path, { at: Date.now(), text });
  return text;
}

/** Fichier d'exercice : la version traduite si elle existe, sinon l'originale (comme le site). */
async function source(file: string, lang: string): Promise<string> {
  if (lang !== 'fr') {
    const t = await siteText('course/' + lang + '/' + file);
    if (t !== null) return t;
  }
  const t = await siteText(file);
  if (t === null) throw new Error('introuvable : ' + file);
  return t;
}

/**
 * Verdicts déjà rendus, par empreinte du programme complet (code du joueur + tests officiels) : le même code
 * renvoyé (nouvel essai, « Faire compter mes réussites passées ») ne repasse pas par le Playground.
 * En mémoire de l'instance, une heure, 500 programmes au plus.
 */
const verdicts = new Map<string, { at: number; ok: boolean }>();
export async function programKey(program: string): Promise<string> {
  const d = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(program));
  return Array.from(new Uint8Array(d), (b) => b.toString(16).padStart(2, '0')).join('');
}
export async function passes(program: string, run = playground): Promise<boolean> {
  const key = await programKey(program);
  const hit = verdicts.get(key);
  if (hit && Date.now() - hit.at < 3_600_000) return hit.ok;
  const ok = testsPassed(await run(program));
  if (verdicts.size >= 500) verdicts.delete(verdicts.keys().next().value as string);
  verdicts.set(key, { at: Date.now(), ok });
  return ok;
}

/** Compile et teste sur le Playground ; une seconde tentative si la connexion tombe (ça arrive). */
export async function playground(code: string, tries = 2): Promise<{ success?: boolean; stdout?: string; stderr?: string }> {
  try {
    const r = await fetch('https://play.rust-lang.org/execute', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ channel: 'stable', mode: 'debug', edition: '2024', crateType: 'bin', tests: true, code, backtrace: false }),
      signal: AbortSignal.timeout(45_000),
    });
    if (!r.ok) throw new Error('playground ' + r.status);
    return await r.json();
  } catch (e) {
    if (tries <= 1) throw e;
    await new Promise((res) => setTimeout(res, 1500));
    return playground(code, tries - 1);
  }
}

/** Fichier d'un défi : toujours rangé dans course/<langue>/ (comme le lit le site). */
export async function defiSource(file: string, lang: string): Promise<string> {
  const t = await siteText('course/' + lang + '/' + file);
  if (t === null) throw new Error('introuvable : ' + file);
  return t;
}

/** Le programme à faire tester : le code du joueur + les tests officiels. */
export async function programFor(e: Exercise, lang: string, code: string): Promise<string> {
  if (e.kind === 'step') {
    const names = e.tests || [];
    const files = await Promise.all(names.map(async (n) => [n, await source('projets/' + e.package + '/tests/' + n + '.rs', lang)] as [string, string]));
    const mine = splitTests(code)[0];
    if (tamperReason(mine)) throw new Error('tamper');
    return mine + '\n' + stepModules(String(e.package), files);
  }
  if (!isLocked(e.file)) return code;
  const tests = splitTests(await source(e.file, lang))[1];
  if (!tests) throw new Error('pas de tests : ' + e.file);
  const mine = splitTests(code)[0];
  if (tamperReason(mine)) throw new Error('tamper');
  return mine + '\n' + tests;
}

// ------------------------------------------------------------------ requêtes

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
  // Une ligne de journal par décision (jamais le code envoyé) : Edge Functions → verify → Logs.
  let logId = '-';
  const verdict = (what: string, reason: string, extra: Record<string, unknown> = {}) => {
    console.log(JSON.stringify({ user: logId, what, ...extra, verdict: reason }));
    return json(200, reason === 'ok' ? { ok: true, valid: true, ...extra } : { ok: true, valid: false, reason });
  };
  if (req.method === 'OPTIONS') return new Response(null, { status: 204, headers: cors(origin) });
  if (req.method !== 'POST') return json(405, { error: 'POST' });

  const url = Deno.env.get('SUPABASE_URL')!;
  const auth = req.headers.get('Authorization') || '';
  const asUser = createClient(url, Deno.env.get('SUPABASE_ANON_KEY')!, { global: { headers: { Authorization: auth } } });
  const { data: who } = await asUser.auth.getUser();
  const user = who && who.user;
  if (!user) return json(401, { error: 'non connecté' });
  logId = user.id.slice(0, 8);
  const db = createClient(url, Deno.env.get('SUPABASE_SERVICE_ROLE_KEY')!, { auth: { persistSession: false } });

  let body: Record<string, unknown>;
  try { body = await req.json(); } catch (_) { return json(400, { error: 'json' }); }
  const action = body.action;
  const kind = body.kind;
  const id = String(body.id || '');
  const lang = String(body.lang || 'fr');
  if (!['start', 'check'].includes(String(action)) || !['ex', 'defi', 'bug', 'golf'].includes(String(kind)) || !/^[a-z0-9_]{1,40}$/.test(id) || !LANGS.includes(lang)) {
    return json(400, { error: 'requête' });
  }

  // garde-fou : 30 appels par minute et par compte
  const since = new Date(Date.now() - 60_000).toISOString();
  const { count } = await db.from('verify_calls').select('*', { count: 'exact', head: true }).eq('user_id', user.id).gte('at', since);
  if ((count || 0) >= PER_MINUTE) return json(429, { error: 'trop de vérifications, réessaie dans une minute' });
  await db.from('verify_calls').insert({ user_id: user.id });
  if (Math.random() < 0.02) {
    await db.from('verify_calls').delete().lt('at', new Date(Date.now() - 86_400_000).toISOString());
    await db.from('bug_runs').delete().lt('day', new Date(Date.now() - 60 * 86_400_000).toISOString().slice(0, 10));
  }

  const raw = await siteText('course/' + lang + '/course.json');
  if (raw === null) return json(502, { error: 'cours introuvable' });
  const course: Course = JSON.parse(raw);

  if (kind === 'golf') {
    // un défi par semaine, une contrainte ; on garde le plus court de chaque joueur
    if (action !== 'check') return json(400, { error: 'requête' });
    const week = Number(body.week);
    const list = course.defis || [];
    if (!Number.isInteger(week) || !golfWeekOk(week, Date.now()) || !list.length) return json(400, { error: 'semaine' });
    const d = list[(week - 1) % list.length];
    const rule = GOLF_RULES[(week - 1) % GOLF_RULES.length];
    if (d.id !== id) return json(400, { error: 'golf' });
    const code = body.code;
    if (typeof code !== 'string' || code.length > 20_000) return json(400, { error: 'code' });
    const what = 'golf:' + week;
    const mine = splitTests(code)[0];
    if (tamperReason(mine)) return verdict(what, 'tamper');
    if (golfBroken(mine, rule)) return verdict(what, 'rule');
    let program: string;
    try {
      const tests = splitTests(await defiSource(d.file, lang))[1];
      if (!tests) return verdict(what, 'no_tests');
      program = mine + '\n' + tests;
    } catch (e) {
      return json(502, { error: String(e) });
    }
    if (!(await passes(program))) return verdict(what, 'tests');
    const chars = golfScore(mine);
    const { data: old } = await db.from('golf_entries').select('chars').eq('user_id', user.id).eq('week', week).maybeSingle();
    if (!old || chars < old.chars) {
      await db.from('golf_entries').upsert({ user_id: user.id, week, defi: id, chars, code: mine, at: new Date().toISOString() });
    }
    // l'XP du classement : la première fois que les tests passent dans la semaine
    await db.from('validations').upsert({ user_id: user.id, item: 'golf:' + week, xp: GOLF_XP, ms: null }, { onConflict: 'user_id,item', ignoreDuplicates: true });
    return verdict(what, 'ok', { chars, best: old ? Math.min(old.chars, chars) : chars, xp: old ? 0 : GOLF_XP });
  }

  if (kind === 'bug') {
    // une partie par jour : le premier départ compte, le temps est mesuré ici
    const day = String(body.day || '');
    const b = bugForDay(day, course.bugs || [], Date.now());
    if (!b || b.id !== id) return json(400, { error: 'bug du jour' });
    const what = 'bug:' + day;
    if (action === 'start') {
      await db.from('bug_runs').upsert({ user_id: user.id, day, bug: id }, { onConflict: 'user_id,day', ignoreDuplicates: true });
      console.log(JSON.stringify({ user: logId, what, verdict: 'start' }));
      return json(200, { ok: true });
    }
    const code = body.code;
    if (typeof code !== 'string' || code.length > MAX_CODE) return json(400, { error: 'code' });
    const now = Date.now();
    const { data: run } = await db.from('bug_runs').select('started_at, ms').eq('user_id', user.id).eq('day', day).maybeSingle();
    if (!run) return verdict(what, 'no_start');
    if (run.ms !== null) return verdict(what, 'ok', { ms: run.ms, already: true });
    const ms = Math.max(0, now - Date.parse(run.started_at));
    let program: string;
    try {
      const tests = splitTests(await defiSource(b.file, lang))[1];
      const mine = splitTests(code)[0];
      if (!tests) return verdict(what, 'no_tests');
      if (tamperReason(mine)) return verdict(what, 'tamper');
      program = mine + '\n' + tests;
    } catch (e) {
      return json(502, { error: String(e) });
    }
    if (!(await passes(program))) return verdict(what, 'tests', { ms });
    if (ms > BUG_LIMIT_MS) return verdict(what, 'late');
    await db.from('bug_runs').update({ ms }).eq('user_id', user.id).eq('day', day).is('ms', null);
    // l'XP du classement : une fois par jour, plus si c'est réparé en moins d'une minute
    const xp = bugXp(ms);
    await db.from('validations').upsert({ user_id: user.id, item: 'bug:' + day, xp, ms }, { onConflict: 'user_id,item', ignoreDuplicates: true });
    return verdict(what, 'ok', { ms, xp });
  }

  if (kind === 'defi') {
    const d = (course.defis || []).find((x) => x.id === id);
    if (!d) return json(404, { error: 'défi inconnu' });
    if (action === 'start') {
      await db.from('defi_starts').upsert({ user_id: user.id, defi: id, started_at: new Date().toISOString() });
      console.log(JSON.stringify({ user: logId, what: 'defi:' + id, verdict: 'start' }));
      return json(200, { ok: true });
    }
    const code = body.code;
    if (typeof code !== 'string' || code.length > MAX_CODE) return json(400, { error: 'code' });
    const now = Date.now();
    const { data: st } = await db.from('defi_starts').select('started_at').eq('user_id', user.id).eq('defi', id).maybeSingle();
    const ms = st ? Math.max(0, now - Date.parse(st.started_at)) : null;
    let program: string;
    try {
      const tests = splitTests(await defiSource(d.file, lang))[1];
      const mine = splitTests(code)[0];
      if (!tests) return verdict('defi:' + id, 'no_tests');
      if (tamperReason(mine)) return verdict('defi:' + id, 'tamper');
      program = mine + '\n' + tests;
    } catch (e) {
      return json(502, { error: String(e) });
    }
    if (!(await passes(program))) return verdict('defi:' + id, 'tests', { ms });
    if (st) await db.from('defi_starts').delete().eq('user_id', user.id).eq('defi', id);
    const xp = defiXp(d, ms);
    const item = 'defi:' + id;
    const tooFast = ms !== null && ms < defiFloorMs(d);
    const { data: old } = await db.from('validations').select('xp, ms').eq('user_id', user.id).eq('item', item).maybeSingle();
    const record = ms !== null && !tooFast && (!old || old.ms === null || ms < old.ms);
    if (!old || record || xp > old.xp) {
      await db.from('validations').upsert({
        user_id: user.id, item,
        xp: Math.max(xp, old ? old.xp : 0),
        ms: record ? ms : old ? old.ms : null,
        at: new Date().toISOString(),
      });
    }
    return verdict('defi:' + id, 'ok', { xp, ms, record, started: !!st, too_fast: tooFast });
  }

  // exercices et étapes de projet
  if (action !== 'check') return json(400, { error: 'requête' });
  const e = course.chapters.flatMap((c) => c.exercises || []).find((x) => x.id === id);
  if (!e) return json(404, { error: 'exercice inconnu' });
  const code = body.code;
  if (typeof code !== 'string' || code.length > MAX_CODE) return json(400, { error: 'code' });
  let program: string;
  try {
    program = await programFor(e, lang, code);
  } catch (err) {
    if (String(err).includes('tamper')) return verdict('ex:' + id, 'tamper');
    return json(502, { error: String(err) });
  }
  if (!(await passes(program))) return verdict('ex:' + id, 'tests');
  const xp = exerciseXp(e.difficulty, body.hint === true, body.solution === true);
  // la première réussite compte, comme sur le site
  await db.from('validations').upsert({ user_id: user.id, item: 'ex:' + id, xp, ms: null }, { onConflict: 'user_id,item', ignoreDuplicates: true });
  return verdict('ex:' + id, 'ok', { xp });
}

// @ts-ignore Deno n'existe pas pendant les tests (site/test/verify.js)
if (typeof Deno !== 'undefined' && Deno.serve) {
  Deno.serve(async (req: Request) => {
    try {
      return await handle(req);
    } catch (e) {
      if (/playground/i.test(String(e)) || (e instanceof DOMException && e.name === 'TimeoutError')) {
        return new Response(JSON.stringify({ error: 'playground', retry: true }), { status: 503, headers: { ...cors(req.headers.get('Origin')), 'Content-Type': 'application/json', 'Retry-After': '30' } });
      }
      return new Response(JSON.stringify({ error: String(e) }), { status: 500, headers: { ...cors(req.headers.get('Origin')), 'Content-Type': 'application/json' } });
    }
  });
}
