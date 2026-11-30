// Comptes dans VS Code : connexion GitHub ou Discord via Supabase, et synchro de .rouille/progress.json
// avec la progression du site en ligne (même ligne de la table `progress`).
// Node pur, sans dépendance et sans `vscode` : extension.js fournit le stockage des secrets et l'ouverture du navigateur.
//
// Sécurité :
// - OAuth en PKCE (S256) : le code reçu par vscode://… ne sert à rien sans le vérificateur, gardé en mémoire 10 minutes.
// - Seule la clé publique « anon » est utilisée ; chaque compte ne lit et n'écrit que sa ligne (RLS, supabase/schema.sql).
// - Le jeton de renouvellement est rangé dans le trousseau du système (SecretStorage), par hôte Supabase.
//   Le jeton d'accès reste en mémoire. Aucun jeton n'est écrit dans un fichier ni dans les journaux.
// - HTTPS obligatoire (HTTP seulement vers 127.0.0.1 / localhost, pour les tests).
// - Les données venues du cloud sont validées (noms, nombres, dates) avant d'être fusionnées dans .rouille/.
'use strict';

const crypto = require('crypto');
const https = require('https');
const http = require('http');
const fs = require('fs');
const path = require('path');

const PROVIDERS = ['github', 'discord'];
const LOGIN_TTL = 10 * 60 * 1000;
const MAX_BODY = 1024 * 1024;
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
const ID = /^[A-Za-z0-9_-]{1,64}$/;
const DAY = /^\d{4}-\d{2}-\d{2}$/;
const FORBIDDEN = new Set(['__proto__', 'constructor', 'prototype']);

// ------------------------------------------------------------------ format de la progression

const okId = (k) => ID.test(k) && !FORBIDDEN.has(k);
const okNum = (v, max) => typeof v === 'number' && Number.isFinite(v) && v >= 0 && v <= max;

/** Garde seulement ce qui a la forme attendue : { done: {id: xp}, quiz: {chapitre: score}, defis: {id: secondes}, days: [AAAA-MM-JJ] }. */
function clean(d) {
  d = d && typeof d === 'object' && !Array.isArray(d) ? d : {};
  const map = (o, max) => {
    const out = {};
    if (o && typeof o === 'object' && !Array.isArray(o)) {
      for (const [k, v] of Object.entries(o)) if (okId(k) && okNum(v, max)) out[k] = v;
    }
    return out;
  };
  const days = Array.isArray(d.days) ? d.days.filter((x) => typeof x === 'string' && DAY.test(x)).slice(-5000) : [];
  return { done: map(d.done, 10000), quiz: map(d.quiz, 1000), defis: map(d.defis, 7 * 86400), days: [...new Set(days)].sort() };
}

/** Progression de la CLI (.rouille/progress.json) → format du site. */
function fromCli(p) {
  p = p || {};
  const pick = (o, field) => {
    const out = {};
    for (const [k, v] of Object.entries((o && typeof o === 'object' && o) || {})) if (v && typeof v === 'object') out[k] = v[field];
    return out;
  };
  return clean({ done: pick(p.done, 'xp'), quiz: pick(p.quiz, 'best'), defis: pick(p.defis, 'best'), days: p.days });
}

/** Fusion sans perte, mêmes règles que le site : meilleure XP, meilleur quiz, meilleur temps, union des jours. */
function merge(a, b) {
  a = clean(a);
  b = clean(b);
  const pick = (x, y, better) => {
    const out = Object.assign({}, x);
    for (const [k, v] of Object.entries(y)) out[k] = out[k] === undefined ? v : better(out[k], v);
    return out;
  };
  return {
    done: pick(a.done, b.done, Math.max),
    quiz: pick(a.quiz, b.quiz, Math.max),
    defis: pick(a.defis, b.defis, Math.min),
    days: [...new Set([...a.days, ...b.days])].sort(),
  };
}

function stable(v) {
  if (Array.isArray(v)) return '[' + v.map(stable).join(',') + ']';
  if (v && typeof v === 'object') return '{' + Object.keys(v).sort().map((k) => JSON.stringify(k) + ':' + stable(v[k])).join(',') + '}';
  return JSON.stringify(v);
}
const same = (a, b) => stable(a) === stable(b);

/**
 * Reporte dans la progression de la CLI ce que le cloud apporte, seulement pour les exercices, chapitres et défis
 * qui existent dans ce cours. Retourne { data, changed }.
 */
function intoCli(p, cloud, course) {
  const data = JSON.parse(JSON.stringify(p && typeof p === 'object' ? p : {}));
  const c = clean(cloud);
  const exIds = new Set();
  const quizLen = {};
  for (const ch of (course && course.chapters) || []) {
    for (const e of ch.exercises || []) exIds.add(e.id);
    if (Array.isArray(ch.quiz) && ch.quiz.length) quizLen[ch.id] = ch.quiz.length;
  }
  const defis = {};
  for (const d of (course && course.defis) || []) defis[d.id] = d;
  let changed = false;
  const obj = (k) => (data[k] && typeof data[k] === 'object' && !Array.isArray(data[k]) ? data[k] : (data[k] = {}));

  for (const [id, xp] of Object.entries(c.done)) {
    if (!exIds.has(id)) continue;
    const done = obj('done');
    const cur = done[id];
    if (!cur || typeof cur !== 'object') { done[id] = { xp }; changed = true; }
    else if (!(cur.xp >= xp)) { cur.xp = xp; changed = true; }
  }
  for (const [id, best] of Object.entries(c.quiz)) {
    const total = quizLen[id];
    if (!total) continue;
    const quiz = obj('quiz');
    const score = Math.min(best, total);
    const cur = quiz[id];
    if (!cur || typeof cur !== 'object' || !(cur.best >= score)) {
      quiz[id] = { best: score, total, xp: score * 5 };
      changed = true;
    }
  }
  for (const [id, time] of Object.entries(c.defis)) {
    const d = defis[id];
    if (!d) continue;
    const all = obj('defis');
    const cur = all[id] && typeof all[id] === 'object' ? all[id] : null;
    if (cur && cur.best <= time) continue;
    const xp = (d.difficulty || 1) * (time <= d.time ? 15 : 5);
    all[id] = { best: time, xp: Math.max((cur && cur.xp) || 0, xp), count: Math.max((cur && cur.count) || 0, 1) };
    changed = true;
  }
  const days = Array.isArray(data.days) ? data.days : [];
  const union = [...new Set([...days, ...c.days])].sort();
  if (union.length !== days.length) { data.days = union; changed = true; }
  return { data, changed };
}

// ------------------------------------------------------------------ configuration

/** Accepte https://hôte (ou http://127.0.0.1 pour les tests) ; retourne l'origine, sans chemin. */
function safeOrigin(u) {
  try {
    const x = new URL(String(u || '').trim());
    const local = ['127.0.0.1', 'localhost', '[::1]'].includes(x.hostname);
    if (x.protocol !== 'https:' && !(x.protocol === 'http:' && local)) return '';
    if (x.username || x.password) return '';
    return x.origin;
  } catch (_) {
    return '';
  }
}

/** Lit site/config.js sans l'exécuter : on cherche juste les valeurs entre guillemets. */
function parseConfig(text) {
  const get = (k) => {
    const m = new RegExp('["\']?' + k + '["\']?\\s*:\\s*["\']([^"\'\\n]*)["\']').exec(String(text || ''));
    return m ? m[1].trim() : '';
  };
  const url = safeOrigin(get('supabaseUrl'));
  const key = get('supabaseAnonKey');
  const site = get('siteUrl');
  return { url, key: /^[\w.-]{20,2000}$/.test(key) ? key : '', siteUrl: safeOrigin(site) ? site : '' };
}

function readConfigFile(root) {
  try {
    return parseConfig(fs.readFileSync(path.join(root, 'site', 'config.js'), 'utf8'));
  } catch (_) {
    return { url: '', key: '', siteUrl: '' };
  }
}

// ------------------------------------------------------------------ HTTP

function request(method, url, opts) {
  opts = opts || {};
  return new Promise((resolve, reject) => {
    const u = new URL(url);
    if (!safeOrigin(u.origin)) return reject(new Error('URL refusée : ' + u.origin));
    const body = opts.body === undefined ? null : Buffer.from(typeof opts.body === 'string' ? opts.body : JSON.stringify(opts.body));
    const headers = Object.assign({ Accept: 'application/json' }, opts.headers || {});
    if (body) {
      headers['Content-Type'] = headers['Content-Type'] || 'application/json';
      headers['Content-Length'] = body.length;
    }
    const lib = u.protocol === 'https:' ? https : http;
    const req = lib.request(u, { method, headers, timeout: opts.timeout || 15000 }, (res) => {
      const chunks = [];
      let size = 0;
      res.on('data', (c) => {
        size += c.length;
        if (size > MAX_BODY) { req.destroy(new Error('réponse trop grosse')); return; }
        chunks.push(c);
      });
      res.on('end', () => {
        const text = Buffer.concat(chunks).toString('utf8');
        let json = null;
        try { json = text ? JSON.parse(text) : null; } catch (_) { /* pas du JSON */ }
        resolve({ status: res.statusCode, json, text });
      });
    });
    req.on('timeout', () => req.destroy(new Error('délai dépassé')));
    req.on('error', reject);
    if (body) req.write(body);
    req.end();
  });
}

function apiError(r) {
  const j = r.json || {};
  const msg = j.error_description || j.msg || j.message || j.error || ('HTTP ' + r.status);
  const e = new Error(String(msg).slice(0, 200));
  e.status = r.status;
  return e;
}

const b64url = (buf) => buf.toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');

// ------------------------------------------------------------------ compte

class Account {
  /**
   * @param {{url:string, key:string}} cfg  projet Supabase (origine https et clé anon)
   * @param {{get(k):Promise<string|undefined>, store(k,v):Promise<void>, delete(k):Promise<void>}} secrets
   */
  constructor(cfg, secrets) {
    this.url = safeOrigin(cfg && cfg.url);
    this.key = (cfg && cfg.key) || '';
    this.secrets = secrets;
    this.slot = 'rouille.session:' + (this.url ? new URL(this.url).host : '');
    this.pending = null;
    this.access = null;
    this.expires = 0;
    this.user = null;
    this.pseudo = '';
  }

  get enabled() { return !!(this.url && this.key); }
  get host() { return this.url ? new URL(this.url).host : ''; }
  get name() {
    if (this.pseudo) return this.pseudo;
    const m = (this.user && this.user.user_metadata) || {};
    return String(m.full_name || m.user_name || m.preferred_username || m.name || (this.user && this.user.email) || '').slice(0, 80);
  }
  get provider() {
    const p = this.user && this.user.app_metadata && this.user.app_metadata.provider;
    return PROVIDERS.includes(p) ? p : '';
  }

  headers(extra) {
    return Object.assign({ apikey: this.key }, this.access ? { Authorization: 'Bearer ' + this.access } : {}, extra || {});
  }

  /** Prépare la connexion : retourne l'adresse à ouvrir dans le navigateur. */
  beginLogin(provider, redirectTo) {
    if (!this.enabled) throw new Error('comptes non configurés');
    if (!PROVIDERS.includes(provider)) throw new Error('fournisseur inconnu');
    const verifier = b64url(crypto.randomBytes(48));
    const challenge = b64url(crypto.createHash('sha256').update(verifier).digest());
    this.pending = { verifier, until: Date.now() + LOGIN_TTL };
    const q = new URLSearchParams({ provider, redirect_to: redirectTo, code_challenge: challenge, code_challenge_method: 's256' });
    return this.url + '/auth/v1/authorize?' + q.toString();
  }

  /** Retour du navigateur (vscode://…/auth?code=…). Ignore tout retour qui ne suit pas une connexion lancée ici. */
  async finishLogin(query) {
    const q = new URLSearchParams(String(query || '').replace(/^[?#]/, ''));
    const pending = this.pending;
    this.pending = null;
    if (!pending || Date.now() > pending.until) throw new Error('aucune connexion en cours (relance-la depuis VS Code)');
    const err = q.get('error_description') || q.get('error');
    if (err) throw new Error(err.slice(0, 200));
    const code = q.get('code');
    if (!code || !/^[\w-]{6,200}$/.test(code)) throw new Error('code de connexion absent');
    const r = await request('POST', this.url + '/auth/v1/token?grant_type=pkce', {
      headers: { apikey: this.key },
      body: { auth_code: code, code_verifier: pending.verifier },
    });
    if (r.status !== 200) throw apiError(r);
    await this.adopt(r.json);
    await this.loadProfile();
    return this.user;
  }

  async adopt(s) {
    if (!s || typeof s.access_token !== 'string' || typeof s.refresh_token !== 'string' || !s.user || !UUID.test(String(s.user.id))) {
      throw new Error('réponse de connexion invalide');
    }
    this.access = s.access_token;
    this.expires = Date.now() + Math.max(60, Number(s.expires_in) || 3600) * 1000;
    this.user = s.user;
    await this.secrets.store(this.slot, s.refresh_token);
  }

  /** Reprend la session gardée dans le trousseau. Retourne false si aucune (ou si elle a été révoquée). */
  async restore() {
    if (!this.enabled) return false;
    const rt = await this.secrets.get(this.slot);
    if (!rt) return false;
    try {
      await this.refresh(rt);
      await this.loadProfile();
      return true;
    } catch (e) {
      if (e.status >= 400 && e.status < 500) await this.forget();
      throw e;
    }
  }

  async refresh(rt) {
    rt = rt || (await this.secrets.get(this.slot));
    if (!rt) throw Object.assign(new Error('session expirée'), { status: 401 });
    const r = await request('POST', this.url + '/auth/v1/token?grant_type=refresh_token', {
      headers: { apikey: this.key },
      body: { refresh_token: rt },
    });
    if (r.status !== 200) throw apiError(r);
    await this.adopt(r.json);
  }

  async ensure() {
    if (!this.user) throw Object.assign(new Error('non connecté'), { status: 401 });
    if (this.access && Date.now() < this.expires - 60000) return;
    try {
      await this.refresh();
    } catch (e) {
      // Jeton de renouvellement refusé (révoqué, expiré) : on l'oublie, il faudra se reconnecter.
      if (e.status >= 400 && e.status < 500) {
        await this.forget();
        e.status = 401;
      }
      throw e;
    }
  }

  /** Pseudo choisi sur le site (table « profiles »). Facultatif : sans lui, on garde le nom du fournisseur. */
  async loadProfile() {
    try {
      const r = await request('GET', this.url + '/rest/v1/profiles?select=pseudo&user_id=eq.' + this.user.id, { headers: this.headers() });
      const row = r.status === 200 && Array.isArray(r.json) ? r.json[0] : null;
      this.pseudo = row && typeof row.pseudo === 'string' && /^[A-Za-z0-9_-]{3,20}$/.test(row.pseudo) ? row.pseudo : '';
    } catch (_) {
      this.pseudo = '';
    }
  }

  async pull() {
    await this.ensure();
    const r = await request('GET', this.url + '/rest/v1/progress?select=data&user_id=eq.' + this.user.id, { headers: this.headers() });
    if (r.status !== 200) throw apiError(r);
    const row = Array.isArray(r.json) ? r.json[0] : null;
    return clean(row && row.data);
  }

  async push(data) {
    await this.ensure();
    const body = { user_id: this.user.id, data: clean(data), updated_at: new Date().toISOString() };
    const r = await request('POST', this.url + '/rest/v1/progress?on_conflict=user_id', {
      headers: this.headers({ Prefer: 'resolution=merge-duplicates,return=minimal' }),
      body,
    });
    if (r.status < 200 || r.status >= 300) throw apiError(r);
  }

  /** Révoque la session côté Supabase (si possible) et efface le jeton du trousseau. */
  async logout() {
    if (this.access) {
      try { await request('POST', this.url + '/auth/v1/logout?scope=local', { headers: this.headers() }); } catch (_) { /* hors ligne : on oublie quand même */ }
    }
    await this.forget();
  }

  async forget() {
    this.access = null;
    this.user = null;
    this.pseudo = '';
    this.expires = 0;
    this.pending = null;
    await this.secrets.delete(this.slot);
  }

  /**
   * Synchro complète : lit le cloud, fusionne avec la progression locale, écrit .rouille/progress.json
   * si le cloud apporte du nouveau, renvoie au cloud si le local apporte du nouveau.
   */
  /** Le compte existe-t-il encore ? Sinon (supprimé côté serveur) on oublie la session. */
  async verify() {
    await this.ensure();
    const r = await request('GET', this.url + '/auth/v1/user', { headers: this.headers() });
    if (r.status === 200) return;
    if (r.status === 401 || r.status === 403 || r.status === 404) {
      await this.forget();
      throw Object.assign(new Error('compte supprimé'), { status: 401, gone: true });
    }
    throw apiError(r);
  }

  async sync(progressFile, course) {
    await this.verify();
    const remote = await this.pull();
    let local = {};
    try { local = JSON.parse(fs.readFileSync(progressFile, 'utf8')); } catch (_) { /* pas encore de progression */ }
    const merged = merge(fromCli(local), remote);
    const { data, changed } = intoCli(local, merged, course);
    if (changed) {
      fs.mkdirSync(path.dirname(progressFile), { recursive: true });
      const tmp = progressFile + '.sync.tmp';
      fs.writeFileSync(tmp, JSON.stringify(data, null, 2));
      fs.renameSync(tmp, progressFile);
    }
    const pushed = !same(merged, remote);
    if (pushed) await this.push(merged);
    return { pulled: changed, pushed };
  }
}

module.exports = { Account, clean, fromCli, merge, intoCli, parseConfig, readConfigFile, safeOrigin, same, request, PROVIDERS };
