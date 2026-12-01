// Tests cachés des défis (supabase/functions/verify/index.ts) : compilés pour de vrai avec rustc.
// Pour chaque défi et chaque langue, la solution officielle passe ses tests visibles et 15 tests cachés ;
// un code qui ne connaît que les réponses des tests visibles échoue.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const { pathToFileURL } = require('node:url');

const ROOT = path.join(__dirname, '..', '..');
const src = fs.readFileSync(path.join(ROOT, 'supabase/functions/verify/index.ts'), 'utf8')
  .replace(/^import \{ createClient \} from 'npm:@supabase\/supabase-js@2';$/m, 'const createClient = () => { throw new Error("hors test"); };')
  .replace(/^import webpush from 'npm:web-push@[\d.]+';$/m, 'const webpush = {};');
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'hidden-'));
fs.writeFileSync(path.join(dir, 'index.ts'), src);

/** Un générateur pseudo-aléatoire reproductible, pour que l'échec éventuel se rejoue. */
function seeded(seed) {
  let s = seed >>> 0;
  return () => { s = (s * 1664525 + 1013904223) >>> 0; return s / 4294967296; };
}
function testPasses(program, name) {
  const file = path.join(dir, name + '.rs');
  const bin = path.join(dir, name + (process.platform === 'win32' ? '.exe' : ''));
  fs.writeFileSync(file, program);
  try {
    execFileSync('rustc', ['--edition', '2024', '--test', '-A', 'warnings', '-o', bin, file], { stdio: 'pipe' });
  } catch (e) {
    throw new Error('ne compile pas : ' + name + '\n' + String(e.stderr).slice(0, 1500));
  }
  try {
    execFileSync(bin, ['--quiet'], { stdio: 'pipe' });
    return true;
  } catch (_) {
    return false;
  }
}

(async () => {
  const v = await import(pathToFileURL(path.join(dir, 'index.ts')).href);
  const course = JSON.parse(fs.readFileSync(path.join(ROOT, 'course/fr/course.json'), 'utf8'));
  let n = 0;
  assert.equal(v.toRoman(1994), 'MCMXCIV');
  assert.ok(v.tamperReason('fn f() { reference_cachee::f() }'), 'le joueur ne peut pas appeler la solution cachée');
  for (const d of course.defis) {
    for (const lang of ['fr', 'en']) {
      const defi = fs.readFileSync(path.join(ROOT, 'course', lang, d.file), 'utf8');
      const sol = fs.readFileSync(path.join(ROOT, lang === 'fr' ? '' : 'course/en', 'solutions', d.file), 'utf8');
      const tests = v.splitTests(defi)[1];
      const ref = v.splitTests(sol)[0];
      const hidden = v.hiddenModules(d.id, lang, ref, seeded(7 + n));
      assert.ok(hidden, 'tests cachés pour ' + d.id);
      assert.ok(testPasses(ref + '\n' + tests + hidden, d.id + '_' + lang), 'la solution passe les tests cachés : ' + d.id + ' (' + lang + ')');
      n++;
    }
    console.log('ok ' + d.id);
  }
  // un tricheur : fizzbuzz qui ne connaît que les nombres des tests visibles
  const tests = v.splitTests(fs.readFileSync(path.join(ROOT, 'course/fr/defis/fizzbuzz.rs'), 'utf8'))[1];
  const nums = [...new Set((tests.match(/fizzbuzz\((\d+)\)/g) || []).map((s) => Number(s.match(/\d+/)[0])))];
  const cheat = 'fn fizzbuzz(n: u32) -> String {\n    match n {\n' + nums.map((x) => '        ' + x + ' => ' + JSON.stringify(x % 15 === 0 ? 'FizzBuzz' : x % 3 === 0 ? 'Fizz' : x % 5 === 0 ? 'Buzz' : String(x)) + '.to_string(),\n').join('') + '        _ => String::new(),\n    }\n}\nfn main() {}\n';
  const ref = v.splitTests(fs.readFileSync(path.join(ROOT, 'solutions/defis/fizzbuzz.rs'), 'utf8'))[0];
  assert.ok(testPasses(cheat + '\n' + tests, 'triche_visible'), 'la triche passe les tests visibles');
  assert.ok(!testPasses(cheat + '\n' + tests + v.hiddenModules('fizzbuzz', 'fr', ref, seeded(1)), 'triche_cachee'), 'mais pas les tests cachés');
  console.log('ok un code qui recopie les réponses visibles échoue aux tests cachés');
  console.log(n + ' défis (fr et en) passent leurs tests cachés');
})().catch((e) => { console.error(e.message || e); process.exit(1); });
