// Règles de la fonction Supabase « push » (supabase/functions/push/index.ts) : qui reçoit un rappel, et quand.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const ROOT = path.join(__dirname, '..', '..');
const src = fs.readFileSync(path.join(ROOT, 'supabase/functions/push/index.ts'), 'utf8')
  .replace(/^import \{ createClient \} from 'npm:@supabase\/supabase-js@2';$/m, 'const createClient = () => { throw new Error("hors test"); };')
  .replace(/^import webpush from 'npm:web-push@[\d.]+';$/m, 'const webpush = {};');
const tmp = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'push-')), 'index.ts');
fs.writeFileSync(tmp, src);

(async () => {
  const p = await import(pathToFileURL(tmp).href);
  let n = 0;
  const test = (name, fn) => { fn(); n++; console.log('ok ' + name); };

  test("l'heure locale suit le fuseau du joueur", () => {
    const at = Date.UTC(2026, 11, 1, 17, 30); // 17 h 30 UTC
    assert.deepEqual(p.localNow('Europe/Paris', at), { day: '2026-12-01', hour: 18 });
    assert.deepEqual(p.localNow('America/Montreal', at), { day: '2026-12-01', hour: 12 });
    assert.deepEqual(p.localNow('Pacific/Auckland', at), { day: '2026-12-02', hour: 6 });
    assert.equal(p.localNow('Pas/Un_Fuseau', at), null);
  });

  test('le numéro du bug est celui du site', () => {
    assert.equal(p.bugNumber('2026-12-01'), 1);
    assert.equal(p.bugNumber('2026-12-31'), 31);
    const app = fs.readFileSync(path.join(ROOT, 'site/app.js'), 'utf8');
    assert.match(app, /const BUG_EPOCH = Date\.UTC\(2026, 11, 1\);/);
  });

  test("seuls les services de push des navigateurs sont appelés", () => {
    for (const ok of ['https://fcm.googleapis.com/fcm/send/abc', 'https://updates.push.services.mozilla.com/wpush/v2/x', 'https://wns2-par02p.notify.windows.com/w/?token=x', 'https://web.push.apple.com/abc'])
      assert.ok(p.PUSH_HOSTS.test(ok), ok);
    for (const bad of ['http://fcm.googleapis.com/x', 'https://evil.example/fcm.googleapis.com/', 'https://fcm.googleapis.com.evil.example/x', 'https://169.254.169.254/latest', 'https://localhost/x'])
      assert.ok(!p.PUSH_HOSTS.test(bad), bad);
  });

  test("un abonnement est vérifié champ par champ", () => {
    const sub = { endpoint: 'https://fcm.googleapis.com/fcm/send/abc', keys: { p256dh: 'B' + 'a'.repeat(86), auth: 'x'.repeat(22) } };
    assert.deepEqual(p.cleanSub({ sub, hour: 18, tz: 'Europe/Paris', lang: 'en' }), { endpoint: sub.endpoint, p256dh: sub.keys.p256dh, auth: sub.keys.auth, hour: 18, tz: 'Europe/Paris', lang: 'en' });
    assert.equal(p.cleanSub({ sub, hour: 24, tz: 'Europe/Paris' }), null);
    assert.equal(p.cleanSub({ sub, hour: 8, tz: 'Nulle/Part' }), null);
    assert.equal(p.cleanSub({ sub: { ...sub, endpoint: 'https://evil.example/x' }, hour: 8, tz: 'UTC' }), null);
    assert.equal(p.cleanSub({ sub: { ...sub, keys: { p256dh: '<script>', auth: 'x' } }, hour: 8, tz: 'UTC' }), null);
    assert.equal(p.cleanSub({ sub, hour: 8, tz: 'UTC', lang: 'de' }).lang, 'fr');
  });

  test('le rappel est dans la langue du joueur et mène au Bug du jour', () => {
    assert.match(p.message('fr', '2026-12-03').title, /n°3$/);
    assert.match(p.message('en', '2026-12-03').title, /#3$/);
    assert.match(p.message('fr', '2026-12-03').url, /#\/bug$/);
  });

  console.log(n + ' tests de la fonction push OK');
})().catch((e) => { console.error(e); process.exit(1); });
