// Tests du compte de l'extension (vscode-extension/account.js) contre un faux Supabase local.
// Usage : node vscode-extension/test/account.js   (aucun réseau, aucun vrai compte).
'use strict';
const http = require('http');
const crypto = require('crypto');
const fs = require('fs');
const os = require('os');
const path = require('path');
const A = require('../account');

let failures = 0;
const ok = (cond, msg) => { console.log((cond ? '  ✅ ' : '  ❌ ') + msg); if (!cond) failures++; };
const rejects = async (p, re, msg) => {
  try { await p; ok(false, msg + ' (aucune erreur)'); } catch (e) { ok(re.test(e.message), msg + ' : ' + e.message); }
};

const KEY = 'anon-key-pour-les-tests-0123456789';
const USER = { id: '11111111-2222-4333-8444-555555555555', user_metadata: { user_name: 'ferris' }, app_metadata: { provider: 'github' } };
const course = {
  chapters: [
    { id: 'variables', quiz: [1, 2, 3], exercises: [{ id: 'variables1' }, { id: 'variables2' }] },
    { id: 'fonctions', quiz: [], exercises: [{ id: 'fonctions1' }] },
  ],
  defis: [{ id: 'fizzbuzz', time: 180, difficulty: 1 }],
};

function fakeSupabase() {
  const st = { challenge: null, codes: new Set(), refresh: new Set(), access: new Set(), row: null, logouts: 0, pseudo: null };
  const server = http.createServer((req, res) => {
    let body = '';
    req.on('data', (c) => (body += c));
    req.on('end', () => {
      const u = new URL(req.url, 'http://x');
      const send = (code, j) => { res.writeHead(code, { 'Content-Type': 'application/json' }); res.end(j === undefined ? '' : JSON.stringify(j)); };
      if (req.headers.apikey !== KEY) return send(401, { message: 'apikey manquante' });
      const j = body ? JSON.parse(body) : {};
      const session = () => {
        const access = crypto.randomBytes(8).toString('hex');
        const refresh = crypto.randomBytes(8).toString('hex');
        st.access.add(access);
        st.refresh.add(refresh);
        return { access_token: access, refresh_token: refresh, expires_in: 3600, user: USER };
      };
      const bearer = (req.headers.authorization || '').replace('Bearer ', '');
      if (u.pathname === '/auth/v1/token' && u.searchParams.get('grant_type') === 'pkce') {
        const hash = crypto.createHash('sha256').update(j.code_verifier || '').digest('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
        if (!st.codes.has(j.auth_code) || hash !== st.challenge) return send(400, { error_description: 'code ou vérificateur invalide' });
        st.codes.delete(j.auth_code);
        return send(200, session());
      }
      if (u.pathname === '/auth/v1/token' && u.searchParams.get('grant_type') === 'refresh_token') {
        if (!st.refresh.delete(j.refresh_token)) return send(400, { error_description: 'Invalid Refresh Token' });
        return send(200, session());
      }
      if (u.pathname === '/auth/v1/logout') { st.access.delete(bearer); st.refresh.clear(); st.logouts++; return send(204); }
      if (u.pathname === '/auth/v1/user') {
        if (!st.access.has(bearer)) return send(401, { message: 'JWT invalide' });
        return st.deleted ? send(403, { code: 'user_not_found', message: 'User from sub claim in JWT does not exist' }) : send(200, USER);
      }
      if (u.pathname === '/rest/v1/profiles') {
        if (!st.access.has(bearer)) return send(401, { message: 'JWT invalide' });
        return send(200, st.pseudo ? [{ pseudo: st.pseudo }] : []);
      }
      if (u.pathname === '/rest/v1/progress') {
        if (!st.access.has(bearer)) return send(401, { message: 'JWT invalide' });
        if (req.method === 'GET') {
          if (u.searchParams.get('user_id') !== 'eq.' + USER.id) return send(403, { message: 'RLS' });
          return send(200, st.row ? [{ data: st.row }] : []);
        }
        if (j.user_id !== USER.id) return send(403, { message: 'RLS' });
        st.row = j.data;
        return send(201);
      }
      send(404, { message: 'inconnu' });
    });
  });
  return new Promise((r) => server.listen(0, '127.0.0.1', () => r({ server, st, url: 'http://127.0.0.1:' + server.address().port })));
}

function vault() {
  const m = new Map();
  return { m, get: async (k) => m.get(k), store: async (k, v) => { m.set(k, v); }, delete: async (k) => { m.delete(k); } };
}

(async () => {
  console.log('▶ Validation des données du cloud');
  const dirty = JSON.parse('{"done":{"variables1":10,"__proto__":99,"x y":5,"variables2":-3,"fonctions1":"20"},"quiz":{"variables":2},"defis":{"fizzbuzz":95,"lent":1e12},"days":["2026-11-29","pas une date",3,"2026-11-29"]}');
  const c = A.clean(dirty);
  ok(JSON.stringify(c.done) === '{"variables1":10}', 'done filtré : ' + JSON.stringify(c.done));
  ok(({}).polluted === undefined && !Object.prototype.hasOwnProperty.call(c.done, '__proto__'), '__proto__ ignoré');
  ok(JSON.stringify(c.defis) === '{"fizzbuzz":95}' && c.days.length === 1, 'défis et jours filtrés');
  ok(JSON.stringify(A.clean(null)) === '{"done":{},"quiz":{},"defis":{},"days":[]}', 'données absentes → progression vide');

  console.log('▶ Conversion CLI ↔ site et fusion');
  const cli = { done: { variables1: { xp: 10, date: '2026-11-28' } }, quiz: { variables: { best: 1, total: 3, xp: 5 } }, defis: { fizzbuzz: { best: 200, xp: 5, count: 2 } }, days: ['2026-11-28'], hints: ['variables1'] };
  const site = { done: { variables2: 20, fonctions1: 10, inconnu9: 30 }, quiz: { variables: 3 }, defis: { fizzbuzz: 120 }, days: ['2026-11-29'] };
  const merged = A.merge(A.fromCli(cli), site);
  ok(merged.done.variables1 === 10 && merged.done.variables2 === 20 && merged.quiz.variables === 3 && merged.defis.fizzbuzz === 120, 'fusion : meilleur de chaque côté');
  ok(merged.done.inconnu9 === 30, 'un exercice inconnu de ce cours reste dans le cloud');
  const { data, changed } = A.intoCli(cli, merged, course);
  ok(changed && data.done.variables2.xp === 20 && data.done.fonctions1.xp === 10 && !data.done.inconnu9, 'exercices du cloud reportés, inconnus ignorés');
  ok(data.quiz.variables.best === 3 && data.quiz.variables.total === 3 && data.quiz.variables.xp === 15, 'quiz : ' + JSON.stringify(data.quiz.variables));
  ok(data.defis.fizzbuzz.best === 120 && data.defis.fizzbuzz.xp === 15 && data.defis.fizzbuzz.count === 2, 'défi : ' + JSON.stringify(data.defis.fizzbuzz));
  ok(data.hints[0] === 'variables1' && data.days.length === 2, 'indices et jours conservés');
  ok(!A.intoCli(data, merged, course).changed, 'deuxième passage : rien à changer');

  console.log('▶ Configuration');
  const js = A.parseConfig("window.ROUILLE_CONFIG = {\n  supabaseUrl: 'https://abcd.supabase.co/',\n  supabaseAnonKey: 'eyJhbGciOiJIUzI1NiJ9.abc.def',\n  siteUrl: 'https://exemple.github.io/r/',\n};");
  ok(js.url === 'https://abcd.supabase.co' && js.key === 'eyJhbGciOiJIUzI1NiJ9.abc.def' && js.siteUrl === 'https://exemple.github.io/r/', 'config.js du dépôt lue sans l\'exécuter');
  const ci = A.parseConfig('window.ROUILLE_CONFIG = {"supabaseUrl":"https://abcd.supabase.co","supabaseAnonKey":"eyJhbGciOiJIUzI1NiJ9.abc.def"};\n');
  ok(ci.url && ci.key, 'config.js écrite par la CI lue');
  ok(!A.parseConfig("supabaseUrl: 'http://abcd.supabase.co', supabaseAnonKey: 'eyJhbGciOiJIUzI1NiJ9.abc.def'").url, 'HTTP non local refusé');
  ok(!A.safeOrigin('javascript:alert(1)') && !A.safeOrigin('https://moi:secret@abcd.supabase.co'), 'adresses douteuses refusées');
  ok(!A.parseConfig('').url, 'config vide : comptes désactivés');
  await rejects(A.request('GET', 'http://exemple.com/'), /refusée/, 'requête HTTP vers un hôte distant bloquée');

  console.log('▶ Connexion PKCE contre un faux Supabase');
  const fake = await fakeSupabase();
  const secrets = vault();
  const acct = new A.Account({ url: fake.url, key: KEY }, secrets);
  ok(acct.enabled && acct.host.startsWith('127.0.0.1'), 'compte activé pour ' + acct.host);
  await rejects(acct.finishLogin('code=abcdef123'), /aucune connexion en cours/, 'retour sans connexion lancée refusé');
  const authorize = new URL(acct.beginLogin('github', 'vscode://rouille-academy.rouille-academy/auth'));
  ok(authorize.pathname === '/auth/v1/authorize' && authorize.searchParams.get('code_challenge_method') === 's256' && authorize.searchParams.get('provider') === 'github', 'adresse d\'autorisation PKCE (S256)');
  ok(!authorize.search.includes(KEY) && !authorize.searchParams.has('code_verifier'), 'ni clé ni vérificateur dans l\'adresse');
  ok(authorize.searchParams.get('redirect_to') === 'vscode://rouille-academy.rouille-academy/auth', 'retour vers VS Code');
  try { acct.beginLogin('google', 'vscode://x/auth'); ok(false, 'fournisseur inconnu accepté'); } catch (_) { ok(true, 'fournisseur inconnu refusé'); }
  fake.st.challenge = new URL(acct.beginLogin('github', 'vscode://rouille-academy.rouille-academy/auth')).searchParams.get('code_challenge');
  fake.st.codes.add('bon-code-123');
  await rejects(acct.finishLogin('error=access_denied&error_description=Refus%C3%A9'), /Refusé/, 'refus dans le navigateur remonté');
  await rejects(acct.finishLogin('code=bon-code-123'), /aucune connexion en cours/, 'une connexion ne sert qu\'une fois');
  fake.st.challenge = new URL(acct.beginLogin('github', 'vscode://rouille-academy.rouille-academy/auth')).searchParams.get('code_challenge');
  await acct.finishLogin('code=bon-code-123');
  ok(acct.user && acct.name === 'ferris' && acct.provider === 'github', 'connecté : ' + acct.name);
  fake.st.pseudo = 'Crabe_42';
  await acct.loadProfile();
  ok(acct.name === 'Crabe_42', 'pseudo choisi sur le site affiché : ' + acct.name);
  fake.st.pseudo = '<img onerror=x>';
  await acct.loadProfile();
  ok(acct.name === 'ferris', 'pseudo invalide ignoré');
  fake.st.pseudo = null;
  ok(secrets.m.size === 1 && fake.st.refresh.has([...secrets.m.values()][0]), 'jeton de renouvellement rangé dans le trousseau, seul');
  ok([...secrets.m.keys()][0] === 'rouille.session:' + acct.host, 'jeton rangé par hôte Supabase');

  const thief = new A.Account({ url: fake.url, key: KEY }, vault());
  fake.st.challenge = new URL(thief.beginLogin('github', 'vscode://x/auth')).searchParams.get('code_challenge');
  fake.st.challenge = 'challenge-d-une-autre-session';
  fake.st.codes.add('code-intercepte');
  await rejects(thief.finishLogin('code=code-intercepte'), /invalide/, 'code intercepté inutilisable sans le bon vérificateur');

  console.log('▶ Synchro dans les deux sens');
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'rouille-sync-'));
  const file = path.join(dir, '.rouille', 'progress.json');
  fs.mkdirSync(path.dirname(file));
  fs.writeFileSync(file, JSON.stringify(cli));
  fake.st.row = site;
  const r1 = await acct.sync(file, course);
  const after = JSON.parse(fs.readFileSync(file, 'utf8'));
  ok(r1.pulled && after.done.variables2 && after.quiz.variables.best === 3, 'le cloud complète .rouille/progress.json');
  ok(r1.pushed && fake.st.row.done.variables1 === 10 && fake.st.row.done.inconnu9 === 30 && fake.st.row.defis.fizzbuzz === 120, 'le cloud reçoit le local sans rien perdre');
  const r2 = await acct.sync(file, course);
  ok(!r2.pulled && !r2.pushed, 'deuxième synchro : rien à faire');
  ok(!fs.readdirSync(path.dirname(file)).some((f) => f.endsWith('.tmp')), 'écriture atomique (aucun fichier temporaire restant)');

  console.log('▶ Session reprise, expirée, déconnexion');
  const old = [...secrets.m.values()][0];
  const again = new A.Account({ url: fake.url, key: KEY }, secrets);
  ok(await again.restore(), 'session reprise depuis le trousseau au démarrage');
  ok((await again.pull()).done.variables2 === 20, 'lecture après reprise');
  ok([...secrets.m.values()][0] !== old, 'jeton de renouvellement tourné à la reprise');
  const staleVault = vault();
  staleVault.m.set('rouille.session:' + acct.host, old);
  const stale = new A.Account({ url: fake.url, key: KEY }, staleVault);
  await rejects(stale.restore(), /Invalid Refresh Token/, 'ancien jeton de renouvellement (déjà tourné) refusé');
  ok(!stale.user && !staleVault.m.size, 'session refusée : oubliée, il faut se reconnecter');
  staleVault.m.set('rouille.session:' + acct.host, old);
  const expiring = new A.Account({ url: fake.url, key: KEY }, staleVault);
  expiring.user = USER;
  await rejects(expiring.pull(), /Invalid Refresh Token/, 'jeton d\'accès expiré + renouvellement refusé : erreur claire');
  ok(!expiring.user && !staleVault.m.size, '… et la session est oubliée');
  await again.logout();
  ok(!again.user && !secrets.m.size && fake.st.logouts === 1 && fake.st.refresh.size === 0, 'déconnexion : session révoquée côté serveur et effacée du trousseau');
  ok(!(await new A.Account({ url: fake.url, key: KEY }, secrets).restore()), 'après déconnexion, rien à reprendre');
  const expired = new A.Account({ url: fake.url, key: KEY }, vault());
  expired.beginLogin('discord', 'vscode://x/auth');
  expired.pending.until = Date.now() - 1;
  await rejects(expired.finishLogin('code=bon-code-123'), /aucune connexion en cours/, 'connexion lancée il y a plus de 10 minutes refusée');

  console.log('▶ Compte supprimé côté serveur');
  const goneVault = vault();
  const gone = new A.Account({ url: fake.url, key: KEY }, goneVault);
  fake.st.challenge = new URL(gone.beginLogin('github', 'vscode://x/auth')).searchParams.get('code_challenge');
  fake.st.codes.add('code-supprime');
  await gone.finishLogin('code=code-supprime');
  fake.st.deleted = true;
  const rowBefore = JSON.stringify(fake.st.row);
  try { await gone.sync(file, course); ok(false, 'synchro acceptée pour un compte supprimé'); } catch (e) { ok(e.gone && e.status === 401, 'compte supprimé détecté : ' + e.message); }
  ok(!gone.user && !goneVault.m.size, '… session oubliée et trousseau vidé');
  ok(JSON.stringify(fake.st.row) === rowBefore, '… et rien n’a été envoyé');
  fake.st.deleted = false;

  fake.server.close();
  fs.rmSync(dir, { recursive: true, force: true });
  console.log(failures ? '\n❌ ' + failures + ' échec(s)' : '\n🎉 compte OK');
  process.exit(failures ? 1 : 0);
})().catch((e) => { console.error(e); process.exit(2); });
