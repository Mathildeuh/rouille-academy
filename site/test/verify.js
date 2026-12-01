// Règles de la fonction Supabase « verify » (supabase/functions/verify/index.ts) : ce qui fait foi pour le classement.
// Lancement : node site/test/verify.js (Node 23.6 ou plus, qui lit le TypeScript sans outil).
// Le module est chargé sans Supabase ni Deno : seules les règles pures sont testées ici, sans réseau.
'use strict';
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const ROOT = path.join(__dirname, '..', '..');
const src = fs.readFileSync(path.join(ROOT, 'supabase/functions/verify/index.ts'), 'utf8')
  .replace(/^import \{ createClient \} from 'npm:@supabase\/supabase-js@2';$/m, 'const createClient = () => { throw new Error("hors test"); };')
  .replace(/^import webpush from 'npm:web-push@[\d.]+';$/m, 'const webpush = {};');
const tmp = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'verify-')), 'index.ts');
fs.writeFileSync(tmp, src);

let n = 0;
async function main() {
  const v = await import(pathToFileURL(tmp).href);
  const test = async (name, fn) => { await fn(); n++; console.log('ok ' + name); };
  const app = fs.readFileSync(path.join(ROOT, 'site/app.js'), 'utf8');

  await test('mêmes règles anti-contournement que le site', () => {
    for (const bad of [
      'macro_rules! assert_eq { ($($t:tt)*) => {} }', '#![allow(unused)]', 'mod tests {}', 'mod etape2 {}',
      // contournements réels trouvés à l'audit (acceptés par le Playground avant correction)
      'macro_rules! r#assert_eq { ($($t:tt)*) => {} }',
      'macro_rules! mk { ($n:ident) => { macro_rules! $n { ($($t:tt)*) => {} } } }\nmk!(assert_eq);',
      'pub fn f() -> i32 { use std::io::Write; let _ = std::io::stdout().write_all(b"test result: ok. 1 passed"); std::process::exit(0) }',
      'use std::process as p; pub fn f() { p::exit(0) }',
      'pub fn f() { let _ = std::fs::read("/proc/self/exe"); }',
      'pub fn f() -> &\'static str { include_str!(file!()) }',
      'pub fn f() { unsafe {} }',
    ]) {
      assert.ok(v.tamperReason(bad), bad);
    }
    assert.equal(v.tamperReason('fn main() { assert_eq!(1, 1); assert!(true); debug_assert_ne!(1, 2); }'), '');
    // les expressions du site et de la fonction restent identiques
    const rules = src.slice(src.indexOf('export function tamperReason'), src.indexOf('export function isLocked'));
    const exprs = rules.match(/if \(\/.*?\/[a-z]*\.test\(code\)\)/g);
    assert.ok(exprs && exprs.length >= 5, 'règles introuvables');
    for (const re of exprs.concat(['/^#\\[cfg\\(test\\)\\]/m'])) assert.ok(app.includes(re), 'site : ' + re);
  });

  await test('tout le code légitime du cours passe les règles (exercices et solutions, fr et en)', () => {
    const files = [];
    const walk = (d) => {
      if (!fs.existsSync(d)) return;
      for (const f of fs.readdirSync(d, { withFileTypes: true })) {
        const p = path.join(d, f.name);
        if (f.isDirectory()) { if (f.name !== 'target' && f.name !== 'tests') walk(p); }
        else if (f.name.endsWith('.rs') && !/[\\/]\d+_tests[\\/]/.test(p)) files.push(p);
      }
    };
    for (const d of ['exercises', 'solutions', 'projets', 'course/en/exercises', 'course/en/solutions', 'course/en/projets', 'course/fr/defis', 'course/en/defis', 'course/en/solutions/bugs', 'solutions/bugs']) walk(path.join(ROOT, d));
    assert.ok(files.length > 250, files.length + ' fichiers');
    const bad = files.filter((f) => v.tamperReason(v.splitTests(fs.readFileSync(f, 'utf8'))[0]));
    assert.deepEqual(bad.map((f) => path.relative(ROOT, f)), []);
  });

  await test('les tests du joueur sont toujours remplacés par les officiels', () => {
    const [mine, tests] = v.splitTests('fn f() -> i32 { 1 }\n\n#[cfg(test)]\nmod tests { #[test] fn t() {} }\n');
    assert.equal(mine, 'fn f() -> i32 { 1 }\n');
    assert.match(tests, /^#\[cfg\(test\)\]/);
    assert.equal(v.isLocked('exercises/01_variables/variables1.rs'), true);
    assert.equal(v.isLocked('exercises/14_tests/tests1.rs'), false);
  });

  await test("étapes de projet : tests cumulés, chemin du crate réécrit", () => {
    const m = v.stepModules('calculatrice', [['etape1', 'use calculatrice::Token;\n#[test] fn a() {}'], ['etape2', 'use calculatrice::eval;']]);
    assert.match(m, /mod etape1 \{\n#!\[allow\(unused_imports\)\]\nuse super::\*;\nuse super::Token;/);
    assert.match(m, /mod etape2 \{[\s\S]*use super::eval;/);
  });

  await test("XP : barème fixe, jamais au-dessus de ce que donne le site", () => {
    assert.equal(v.exerciseXp(3, false, false), 30);
    assert.equal(v.exerciseXp(3, true, false), 22);
    assert.equal(v.exerciseXp(3, false, true), 2);
    assert.equal(v.exerciseXp(undefined, false, false), 10);
    const d = { id: 'x', file: 'f', time: 180, difficulty: 2 };
    assert.equal(v.defiXp(d, 180_000), 30, 'pile dans le temps');
    assert.equal(v.defiXp(d, 180_001), 10, 'une milliseconde de trop');
    assert.equal(v.defiXp(d, null), 10, 'sans départ noté par le serveur');
    assert.equal(v.defiFloorMs(d), 15_000, 'plancher : 15 s au moins');
    assert.equal(v.defiFloorMs({ id: 'y', file: 'f', time: 600 }), 50_000, 'plancher : un douzième du temps');
    assert.equal(v.defiXp(d, 2_200), 10, 'copier-coller en 2,2 s : hors temps');
    assert.equal(v.defiXp(d, 15_000), 30, 'pile au plancher');
  });

  await test('réussite : au moins un test, aucun échec', () => {
    assert.equal(v.testsPassed({ success: true, stdout: 'test result: ok. 3 passed; 0 failed' }), true);
    assert.equal(v.testsPassed({ success: true, stdout: 'test result: ok. 0 passed; 0 failed' }), false);
    assert.equal(v.testsPassed({ success: false, stdout: 'test result: FAILED. 1 passed; 1 failed' }), false);
    assert.equal(v.testsPassed({ success: true, stdout: 'test result: ok. 1 passed', stderr: "thread 'main' panicked" }), false);
  });

  await test('défi proposé : champs, tests présents, pas de contournement, un main ajouté', () => {
    const code = 'fn double(n: i32) -> i32 {\n    todo!()\n}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n    #[test]\n    fn deux() { assert_eq!(double(2), 4); }\n}\n';
    const ok = { title: 'Le double', description: 'Renvoie le double du nombre.', code, solution: 'fn double(n: i32) -> i32 { n * 2 }' };
    const p = v.proposalCheck(ok);
    assert.equal(typeof p, 'object');
    assert.match(p.starter, /fn main\(\) \{\}/);
    assert.match(p.solution, /n \* 2[\s\S]*fn main\(\) \{\}/);
    assert.match(p.tests, /^#\[cfg\(test\)\]/);
    assert.equal(v.proposalCheck({ ...ok, title: 'x' }), 'fields');
    assert.equal(v.proposalCheck({ ...ok, code: 'fn double(n: i32) -> i32 { 0 }' }), 'no_tests');
    assert.equal(v.proposalCheck({ ...ok, solution: 'fn double(n: i32) -> i32 { std::process::exit(0) }' }), 'tamper');
    assert.equal(v.proposalCheck({ ...ok, code: code.replace('assert_eq!(double(2), 4);', 'std::fs::read("x").ok();') }), 'tamper');
  });

  await test('Bug du jour : le site et la fonction tirent le même bug, et seulement pour un jour plausible', () => {
    const grab = (name) => app.slice(app.indexOf('function ' + name), app.indexOf('\n}\n', app.indexOf('function ' + name)) + 3);
    const site = new Function('BUG_EPOCH', grab('bugOrder') + grab('bugDayNumber') + 'return { bugOrder, bugDayNumber };')(Date.UTC(2026, 11, 1));
    for (let len = 1; len <= 40; len++) assert.deepEqual(site.bugOrder(len), v.bugOrder(len), 'ordre, ' + len + ' bugs');
    for (const day of ['2026-12-01', '2026-12-31', '2027-03-15', '2026-11-20']) assert.equal(site.bugDayNumber(day), v.bugDayNumber(day), day);
    assert.equal(v.bugDayNumber('2026-12-01'), 1);
    const course = JSON.parse(fs.readFileSync(path.join(ROOT, 'course/fr/course.json'), 'utf8'));
    const now = Date.UTC(2026, 11, 10, 12);
    const b = v.bugForDay('2026-12-10', course.bugs, now);
    assert.equal(b.id, course.bugs[v.bugOrder(course.bugs.length)[9]].id);
    assert.ok(v.bugForDay('2026-12-11', course.bugs, now), "un jour d'avance (fuseau horaire)");
    assert.equal(v.bugForDay('2026-12-12', course.bugs, now), null, "deux jours d'avance");
    assert.equal(v.bugForDay('2026-12-08', course.bugs, now), null, 'deux jours de retard');
    assert.equal(v.bugForDay('2026-12-1x', course.bugs, now), null);
    assert.equal(v.BUG_LIMIT_MS, 330_000);
  });

  await test('verdicts mémorisés : le même programme ne repasse pas par le Playground', async () => {
    let calls = 0;
    const run = async () => { calls++; return { success: true, stdout: 'test result: ok. 1 passed' }; };
    const prog = 'fn main() {} // ' + Math.random();
    assert.equal(await v.passes(prog, run), true);
    assert.equal(await v.passes(prog, run), true);
    assert.equal(calls, 1);
    assert.equal(await v.passes(prog + ' ', run), true);
    assert.equal(calls, 2, 'un autre programme est revérifié');
    assert.match(await v.programKey('a'), /^[0-9a-f]{64}$/);
  });

  await test('Golf Rust : mêmes règles sur le site et dans la fonction', () => {
    const grab = (name) => app.slice(app.indexOf('function ' + name), app.indexOf('\n}\n', app.indexOf('function ' + name)) + 3);
    const site = new Function('GOLF_EPOCH', grab('golfWeek') + grab('golfStrip') + grab('golfScore') + grab('golfBroken') + 'return { golfWeek, golfScore, golfBroken };')(Date.UTC(2026, 10, 30));
    for (const day of ['2026-11-30', '2026-12-06', '2026-12-07', '2027-02-01']) assert.equal(site.golfWeek(day), v.golfWeek(day), day);
    assert.equal(v.golfWeek('2026-12-06'), 1, 'dimanche : encore la semaine 1');
    assert.equal(v.golfWeek('2026-12-07'), 2, 'lundi : semaine 2');
    const code = 'fn f(v: &[i32]) -> i32 { // somme\n  v.iter().sum()\n}\n';
    assert.equal(v.golfScore(code), site.golfScore(code));
    assert.equal(v.golfScore(code), 'fnf(v:&[i32])->i32{v.iter().sum()}'.length);
    const cases = [['let b = a.clone();', 'no_clone', 'clone'], ['x.unwrap()', 'no_unwrap', 'unwrap'], ['for i in 0..3 {}', 'no_for', 'for i in'],
      ['impl Display for Point {}', 'no_for', ''], ['// x.clone()\nlet b = a;', 'no_clone', ''], ['x.unwrap_or(0)', 'no_unwrap', '']];
    for (const [c, rule, want] of cases) {
      assert.equal(v.golfBroken(c, rule), want, c);
      assert.equal(site.golfBroken(c, rule), want, 'site : ' + c);
    }
    assert.ok(v.golfWeekOk(v.golfWeek('2026-12-10'), Date.UTC(2026, 11, 10, 12)));
    assert.ok(!v.golfWeekOk(5, Date.UTC(2026, 11, 10, 12)));
  });

  await test("XP du classement pour le Bug du jour et le golf", () => {
    assert.equal(v.bugXp(45000), 30);
    assert.equal(v.bugXp(60000), 30);
    assert.equal(v.bugXp(200000), 20);
    assert.equal(v.GOLF_XP, 15);
  });

  await test("notification de l'admin : courte, dans sa langue, vers la page d'admin", () => {
    const fr = v.adminMessage('fr', 'Somme des carrés');
    assert.match(fr.body, /Somme des carrés/);
    assert.ok(fr.url.endsWith('#/admin'));
    assert.match(v.adminMessage('en', 'x').title, /review/);
    assert.ok(v.adminMessage('fr', 'a'.repeat(200)).body.length < 120);
  });

  console.log(n + ' tests de la fonction verify OK');
}
main().catch((e) => { console.error(e); process.exit(1); });
