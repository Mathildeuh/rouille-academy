// Tests de sécurité du site (sans navigateur) : échappement HTML, liens du markdown,
// nettoyage d'une progression importée, politique CSP et absence de secrets dans le dépôt.
// Lancer : node site/test/security.js
'use strict';
const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { execFileSync } = require('node:child_process');

const ROOT = path.join(__dirname, '..', '..');
const read = (f) => fs.readFileSync(path.join(ROOT, f), 'utf8');
const app = read('site/app.js');
const lines = app.split('\n');

/** Le code source d'une fonction ou d'une constante de premier niveau d'app.js. */
function grab(name) {
  const start = lines.findIndex((l) => new RegExp('^(async )?function ' + name + '\\(|^const ' + name + ' =').test(l));
  assert.ok(start >= 0, name + ' introuvable dans app.js');
  if (lines[start].startsWith('const ') && lines[start].endsWith(';')) return lines[start];
  const end = lines.findIndex((l, i) => i > start && /^(\}|\]);?$/.test(l));
  return lines.slice(start, end + 1).join('\n');
}

const course = JSON.parse(read('course/fr/course.json'));
const store = new Map();
const sandbox = {
  S: { course, mode: 'static' },
  t: (k) => k,
  localStorage: { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)) },
};
vm.createContext(sandbox);
const names = ['esc', 'KW', 'TY', 'highlight', 'inline', 'markdown', 'dayKey', 'allExercises', 'cleanProgress', 'mergeProgress', 'IMPORT_EXTRA', 'EXTRA_KEYS', 'cleanExtra', 'mergeExtra', 'TEST_MARK', 'splitTests', 'tamperReason'];
vm.runInContext(names.map(grab).join('\n\n') + '\nthis.api = { ' + names.join(', ') + ' };', sandbox);
const A = sandbox.api;
let n = 0;
// Les objets créés dans le bac à sable ont leur propre Object.prototype : on compare leur JSON.
const same = (a, b, msg) => assert.deepEqual(JSON.parse(JSON.stringify(a)), b, msg);
const test = (name, fn) => { fn(); n++; console.log('ok', name); };

test('esc échappe les cinq caractères dangereux', () => {
  assert.equal(A.esc(`<img src=x onerror="a('b')">&`), '&lt;img src=x onerror=&quot;a(&#39;b&#39;)&quot;&gt;&amp;');
  assert.equal(A.esc(null), '');
});

test('le markdown ne laisse passer ni HTML ni lien javascript:', () => {
  const html = A.markdown('Texte <script>alert(1)</script> **gras**\n\n[a](javascript:alert(1)) [b](data:text/html,x) [c](https://doc.rust-lang.org) [d](#/parcours)\n\n`<b>`');
  assert.ok(!/<script/i.test(html), html);
  assert.ok(html.includes('&lt;script&gt;'));
  assert.ok(!/href="(javascript|data):/i.test(html), html);
  assert.ok(html.includes('href="https://doc.rust-lang.org" target="_blank" rel="noopener"'));
  assert.ok(html.includes('href="#/parcours"'));
  assert.ok(html.includes('<code>&lt;b&gt;</code>'));
  // Un guillemet dans l'adresse ne peut pas sortir de l'attribut href.
  const q = A.markdown('[x](https://a.b/"onmouseover="alert(1))');
  assert.ok(!/href="[^"]*"onmouseover/.test(q), q);
});

test('la coloration du code échappe tout', () => {
  const html = A.highlight('fn main() { let s = "</code><img src=x onerror=alert(1)>"; } // <script>');
  assert.ok(!/<img|<script/i.test(html), html);
});

test('une progression importée ne garde que des valeurs possibles', () => {
  const ex = A.allExercises();
  const e1 = ex.find((e) => (e.difficulty || 1) === 1);
  const ch = course.chapters.find((c) => (c.quiz || []).length > 0);
  const d = course.defis[0];
  const dirty = JSON.parse(JSON.stringify({
    done: { [e1.id]: 10, inconnu: 10, __proto__: 5, constructor: 5 },
    quiz: { [ch.id]: ch.quiz.length + 50, autre: 1 },
    defis: { [d.id]: 0 },
    days: ['2026-01-02', '<img>', '9999-12-31', 42, '2026-01-02'],
  }));
  dirty.done.__proto__ = 7;
  const c = A.cleanProgress(dirty);
  same(Object.keys(c.done), [e1.id]);
  same(c.quiz, {});
  same(c.defis, {});
  same(c.days, ['2026-01-02']);
  assert.ok(!Object.hasOwn(c.done, '__proto__') && typeof c.done.hasOwnProperty === 'function', 'prototype intact');
  // XP impossible pour l'exercice, score de quiz trop grand, texte à la place d'un nombre.
  same(A.cleanProgress({ done: { [e1.id]: 11 } }).done, {});
  same(A.cleanProgress({ done: { [e1.id]: '10' } }).done, {});
  same(A.cleanProgress({ done: { [e1.id]: Infinity } }).done, {});
  for (const bad of [null, 'x', 42, [], { done: [] }]) assert.doesNotThrow(() => A.cleanProgress(bad));
});

test('la fusion garde le meilleur, et seulement du propre', () => {
  const [a, b] = A.allExercises().filter((e) => (e.difficulty || 1) >= 1);
  const d = course.defis[0];
  const m = A.mergeProgress(
    { done: { [a.id]: 2 }, defis: { [d.id]: 60 }, days: ['2026-01-01'] },
    { done: { [a.id]: 10, [b.id]: 1e9 }, defis: { [d.id]: 30 }, days: ['2026-01-02', 'x'] },
  );
  assert.equal(m.done[a.id], 10);
  assert.equal(m.done[b.id], undefined);
  assert.equal(m.defis[d.id], 30);
  same(m.days, ['2026-01-01', '2026-01-02']);
});

test("compte : gels et parties du Bug du jour suivent d'un appareil à l'autre sans se rejouer", () => {
  const m = A.mergeExtra(
    { bug: { '2026-12-01': { tries: ['ko'], done: false } }, freeze: { n: 2, used: [] }, golf: { 1: { chars: 90 } }, carnet: { E0382: { first: '2026-12-02', n: 1 } }, lang: 'x' },
    { bug: { '2026-12-01': { tries: ['ko', 'ko', 'ko', 'ko', 'ko'], done: true, won: false } }, freeze: { n: 1, used: ['2026-11-30'] }, golf: { 1: { chars: 120 } }, carnet: { E0382: { first: '2026-12-01', n: 3 } } },
  );
  assert.equal(m.bug['2026-12-01'].done, true, 'perdue sur un appareil : perdue partout');
  assert.equal(m.freeze.n, 1, 'un gel utilisé ailleurs ne revient pas');
  assert.equal(m.golf[1].chars, 90);
  same(m.carnet.E0382, { first: '2026-12-01', n: 3 });
  assert.equal(m.lang, undefined, 'seules les clés prévues passent');
  same(A.cleanExtra({ bug: 'x', review: [], golf: { a: 'b'.repeat(40000) } }), {});
});

test("un fichier importé ne peut pas toucher aux réglages", () => {
  const ok = (k, v) => A.IMPORT_EXTRA.some(([re, f]) => re.test(k) && f(v));
  assert.ok(ok('draft.exercises/02_types/types1.rs', 'fn main() {}'));
  assert.ok(ok('hint.types1', true));
  for (const [k, v] of [['lang', 'en'], ['guest', true], ['after_login', '#/x'], ['done', {}], ['hint.types1', 'x'], ['draft.x', { a: 1 }], ['draft.x', 'a'.repeat(200001)]]) {
    assert.ok(!ok(k, v), k);
  }
});

test('le code envoyé ne peut pas neutraliser les tests', () => {
  for (const code of [
    'macro_rules! assert_eq { ($($t:tt)*) => {} }',
    '#![cfg(any())]',
    'mod tests {}',
    'mod etape2 { }',
  ]) assert.ok(A.tamperReason(code), code);
  assert.equal(A.tamperReason('fn main() { assert_eq!(1, 1); }'), '');
  const [user, tests] = A.splitTests('fn f() {}\n\n#[cfg(test)]\nmod tests {\n  #[test] fn t() {}\n}\n');
  assert.ok(!user.includes('mod tests') && tests.includes('mod tests'));
});

test('CSP : le script en ligne est le seul autorisé, et sans unsafe-inline', () => {
  const html = read('site/index.html');
  const inline = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)].map((m) => m[1]);
  assert.equal(inline.length, 1, 'un seul script en ligne');
  const hash = "'sha256-" + crypto.createHash('sha256').update(inline[0]).digest('base64') + "'";
  const meta = (html.match(/http-equiv="Content-Security-Policy" content="([^"]+)"/) || [])[1];
  assert.ok(meta, 'CSP du site en ligne');
  const script = meta.split(';').find((d) => d.trim().startsWith('script-src'));
  assert.ok(script.includes(hash), 'hash du script en ligne dans la CSP en ligne');
  assert.ok(!/unsafe-inline|unsafe-eval/.test(script));
  assert.ok(/object-src 'none'/.test(meta) && /base-uri 'none'/.test(meta));
  const server = read('rouille/src/server.rs');
  assert.ok(server.includes(hash.slice(1, -1)), 'hash du script en ligne dans la CSP du serveur local');
  assert.ok(!/\son[a-z]+\s*=/i.test(html.replace(/<meta[^>]*>/g, '')), "pas d'attribut on…= dans index.html");
  assert.ok(!/\son[a-z]+=\\?["']/.test(app), "pas d'attribut on…= dans le HTML généré");
});

test('aucun secret dans le dépôt', () => {
  const files = execFileSync('git', ['ls-files'], { cwd: ROOT, encoding: 'utf8' }).split('\n').filter(Boolean)
    .filter((f) => !/\.(png|ico|woff2|vsix|jpg)$/.test(f) && f !== 'site/test/security.js');
  const bad = [
    /sb_secret_[A-Za-z0-9_-]{10,}/,
    // Une clé Supabase au format JWT (anon ou service_role) : le dépôt n'utilise que la clé sb_publishable_.
    /eyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\./,
    /-----BEGIN [A-Z ]*PRIVATE KEY-----/,
    /\bgh[pousr]_[A-Za-z0-9]{30,}/,
    /\bAKIA[0-9A-Z]{16}\b/,
    /client_secret\s*[:=]\s*["'][^"']{8,}/i,
  ];
  const hits = [];
  for (const f of files) {
    let s;
    try { s = fs.readFileSync(path.join(ROOT, f), 'utf8'); } catch (_) { continue; }
    for (const re of bad) if (re.test(s)) hits.push(f + ' : ' + re);
  }
  assert.deepEqual(hits, []);
  assert.ok(!files.includes('.mcp.json') && !files.some((f) => /(^|\/)\.env(\.|$)/.test(f)), '.mcp.json et .env restent hors du dépôt');
});

test("classement : le plafond d'XP du serveur reste au-dessus du maximum du cours", () => {
  const sql = read('supabase/schema.sql');
  const cap = Number((sql.match(/check \(xp between 0 and (\d+)\)/) || [])[1]);
  assert.ok(cap > 0, 'plafond xp_borne introuvable dans schema.sql');
  // l'XP du classement ne vient jamais du navigateur : il ne peut pas l'écrire, seule la fonction verify ajoute des réussites
  assert.ok(!/from\('profiles'\)\.(update|upsert|insert)\(\{[^}]*\bxp\b/.test(app), "app.js n'envoie pas d'XP au profil");
  assert.match(sql, /revoke insert, update on public\.profiles from authenticated;/);
  assert.match(sql, /grant update \(user_id, pseudo, in_ranking, updated_at\) on public\.profiles to authenticated;/);
  assert.match(sql, /revoke all on public\.validations from anon, authenticated;\ngrant select on public\.validations to authenticated;/);
  assert.ok(!/grant (insert|update|all)[^;]*on public\.(validations|defi_starts|bug_runs|golf_entries|leagues|push_subs|verify_calls)/.test(sql), 'réussites, départs et appels : jamais écrits par le navigateur');
  assert.match(sql, /least\(coalesce\(sum\(v\.xp\), 0\), (\d+)\)/);
  assert.equal(Number(sql.match(/least\(coalesce\(sum\(v\.xp\), 0\), (\d+)\)/)[1]), cap, 'la somme des réussites est plafonnée comme la colonne');
  for (const lang of ['fr', 'en']) {
    const c = JSON.parse(read('course/' + lang + '/course.json'));
    let max = 0;
    for (const ch of c.chapters) {
      for (const e of ch.exercises || []) max += (e.difficulty || 1) * 10;
      max += (ch.quiz || []).length * 5;
    }
    for (const d of c.defis || []) max += (d.difficulty || 1) * 15;
    assert.ok(max <= cap, lang + ' : ' + max + ' XP possibles, plafond ' + cap);
  }
  // le classement ne montre que pseudo et XP, et seulement aux personnes inscrites
  assert.match(sql, /where f\.in_ranking and f\.xp > 0/);
  assert.match(sql, /in_ranking boolean not null default false/);
});

test('aucun script ni police chargé hors du site ; supabase-js figé et vérifié par son empreinte', () => {
  // plus de module à la volée (esm.sh) ni de polices Google : tout vient du site
  assert.doesNotMatch(app, /import\(\s*['"]https?:/, 'import() distant dans app.js');
  const html = read('site/index.html');
  // (fonts.googleapis.com : les polices Google ; l'API Gemini de la page d'admin n'est permise qu'en connect-src)
  for (const host of ['esm.sh', 'fonts.googleapis', 'gstatic']) {
    assert.ok(!html.includes(host), host + ' dans index.html');
    assert.ok(!read('rouille/src/server.rs').includes(host), host + ' dans la CSP du serveur local');
  }
  const csp = (html.match(/Content-Security-Policy" content="([^"]+)"/) || [])[1] || '';
  for (const part of csp.split(';').map((x) => x.trim()).filter((x) => !x.startsWith('connect-src'))) {
    assert.ok(!/anthropic|openai|generativelanguage/.test(part), "API d'IA hors de connect-src : " + part);
  }
  // le fichier copié correspond à l'empreinte que le navigateur exige
  const m = app.match(/const SUPABASE_JS = \{ src: '([^']+)', integrity: '(sha384-[^']+)' \};/);
  assert.ok(m, 'SUPABASE_JS introuvable');
  const file = fs.readFileSync(path.join(ROOT, 'site', m[1]));
  assert.equal('sha384-' + crypto.createHash('sha384').update(file).digest('base64'), m[2], 'empreinte de ' + m[1]);
  assert.match(m[1], /-\d+\.\d+\.\d+\.js$/, 'version exacte dans le nom du fichier');
  // chaque police déclarée existe
  const fonts = read('site/fonts/fonts.css');
  for (const [, f] of fonts.matchAll(/url\("([^"]+)"\)/g)) assert.ok(fs.existsSync(path.join(ROOT, 'site/fonts', f)), f);
});

console.log(n + ' tests de sécurité OK');
