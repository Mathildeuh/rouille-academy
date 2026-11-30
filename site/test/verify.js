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
  .replace(/^import \{ createClient \} from 'npm:@supabase\/supabase-js@2';$/m, 'const createClient = () => { throw new Error("hors test"); };');
const tmp = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'verify-')), 'index.ts');
fs.writeFileSync(tmp, src);

let n = 0;
async function main() {
  const v = await import(pathToFileURL(tmp).href);
  const test = async (name, fn) => { await fn(); n++; console.log('ok ' + name); };
  const app = fs.readFileSync(path.join(ROOT, 'site/app.js'), 'utf8');

  await test('mêmes règles anti-contournement que le site', () => {
    for (const bad of ['macro_rules! assert_eq { ($($t:tt)*) => {} }', '#![allow(unused)]', 'mod tests {}', 'mod etape2 {}']) {
      assert.ok(v.tamperReason(bad), bad);
    }
    assert.equal(v.tamperReason('fn main() { assert_eq!(1, 1); }'), '');
    // les expressions du site et de la fonction restent identiques
    for (const re of ['macro_rules\\s*!\\s*(assert\\w*|debug_assert\\w*|panic|unreachable|todo|unimplemented)\\b', '#!\\s*\\[', '\\bmod\\s+(tests|etape\\d+)\\b', '/^#\\[cfg\\(test\\)\\]/m']) {
      assert.ok(app.includes(re) && src.includes(re), re);
    }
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
  });

  await test('réussite : au moins un test, aucun échec', () => {
    assert.equal(v.testsPassed({ success: true, stdout: 'test result: ok. 3 passed; 0 failed' }), true);
    assert.equal(v.testsPassed({ success: true, stdout: 'test result: ok. 0 passed; 0 failed' }), false);
    assert.equal(v.testsPassed({ success: false, stdout: 'test result: FAILED. 1 passed; 1 failed' }), false);
    assert.equal(v.testsPassed({ success: true, stdout: 'test result: ok. 1 passed', stderr: "thread 'main' panicked" }), false);
  });

  console.log(n + ' tests de la fonction verify OK');
}
main().catch((e) => { console.error(e); process.exit(1); });
