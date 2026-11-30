// Rouille Academy — extension VS Code.
// JavaScript pur, sans dépendance : tout le travail lourd est fait par la CLI `cargo rouille`.
// Les textes viennent de course/<langue>/ui.json (même fichier que la CLI et le site).
'use strict';

const vscode = require('vscode');
const cp = require('child_process');
const fs = require('fs');
const path = require('path');
const A = require('./account');

let root = null;
let course = { chapters: [], defis: [] };
let ui = {};
let lints = [];
let errorsDb = {};
let stats = null;

let compileDiags, coachDiags, output, statusItem, defiItem, tree;
/** fsPath (minuscule) -> [{ range, data }] : résultats bruts de la dernière vérification. */
const lastResults = new Map();
let checking = false;
let defiTimer = null;

// ------------------------------------------------------------------ utilitaires

function t(key, args) {
  let s = ui[key] !== undefined ? ui[key] : key;
  if (args) for (const [k, v] of Object.entries(args)) s = s.split('{' + k + '}').join(String(v));
  return s;
}

function key(p) {
  return path.normalize(p).toLowerCase();
}

function findRoot() {
  for (const f of vscode.workspace.workspaceFolders || []) {
    let dir = f.uri.fsPath;
    for (let i = 0; i < 6; i++) {
      if (fs.existsSync(path.join(dir, 'course')) && fs.existsSync(path.join(dir, 'rouille', 'Cargo.toml'))) return dir;
      const up = path.dirname(dir);
      if (up === dir) break;
      dir = up;
    }
  }
  return null;
}

function loadCourse() {
  let lang = 'fr';
  try {
    lang = fs.readFileSync(path.join(root, '.rouille', 'lang'), 'utf8').trim() || 'fr';
  } catch (_) { /* défaut */ }
  if (!fs.existsSync(path.join(root, 'course', lang, 'course.json'))) lang = 'fr';
  const dir = path.join(root, 'course', lang);
  const read = (f, d) => {
    try {
      return JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8'));
    } catch (_) {
      return d;
    }
  };
  course = read('course.json', { chapters: [], defis: [] });
  ui = read('ui.json', {});
  errorsDb = read('errors.json', {});
  lints = read('lints.json', [])
    .map((l) => {
      try {
        return Object.assign({}, l, { re: new RegExp(l.pattern, 'gm') });
      } catch (_) {
        return null;
      }
    })
    .filter(Boolean);
  course.lessonDir = dir;
}

function readProgress() {
  try {
    return JSON.parse(fs.readFileSync(path.join(root, '.rouille', 'progress.json'), 'utf8'));
  } catch (_) {
    return {};
  }
}

function allExercises() {
  const out = [];
  for (const ch of course.chapters) for (const e of ch.exercises || []) out.push(Object.assign({ chapter: ch.id }, e));
  return out;
}

function isDone(p, id) {
  return !!(p.done && p.done[id]);
}

function arenaPath() {
  return path.join(root, '.rouille', 'arena', 'defi.rs');
}

function relOf(fsPath) {
  return path.relative(root, fsPath).split(path.sep).join('/');
}

/** Exercice correspondant à un fichier (pour un projet : la première étape non finie). */
function exerciseForFile(fsPath) {
  if (!root) return null;
  const rel = relOf(fsPath);
  const matches = allExercises().filter((e) => e.file === rel);
  if (!matches.length) return null;
  const p = readProgress();
  return matches.find((e) => !isDone(p, e.id)) || matches[matches.length - 1];
}

function isLearningFile(fsPath) {
  if (!root) return false;
  const rel = relOf(fsPath);
  return rel.startsWith('exercises/') || rel.startsWith('projets/') || key(fsPath) === key(arenaPath());
}

function exById(id) {
  return allExercises().find((e) => e.id === id);
}

function runCli(args) {
  return new Promise((resolve, reject) => {
    cp.execFile(
      'cargo',
      ['rouille', ...args, '--json'],
      { cwd: root, maxBuffer: 64 * 1024 * 1024, windowsHide: true },
      (err, stdout, stderr) => {
        const line = (stdout || '').trim().split(/\r?\n/).filter((l) => l.startsWith('{')).pop();
        if (line) {
          try {
            const j = JSON.parse(line);
            if (j.error) return reject(new Error(j.error));
            return resolve(j);
          } catch (_) { /* tombe dans l'erreur ci-dessous */ }
        }
        reject(new Error((stderr || '').trim() || (err && err.message) || 'cargo rouille'));
      }
    );
  });
}

async function openFile(fsPath, column) {
  const doc = await vscode.workspace.openTextDocument(fsPath);
  return vscode.window.showTextDocument(doc, { viewColumn: column || vscode.ViewColumn.One, preview: false });
}

function currentExercise() {
  const ed = vscode.window.activeTextEditor;
  if (ed) {
    const ex = exerciseForFile(ed.document.uri.fsPath);
    if (ex) return ex;
  }
  const p = readProgress();
  return allExercises().find((e) => !isDone(p, e.id)) || null;
}

// ------------------------------------------------------------------ diagnostics de compilation

function toRange(l1, c1, l2, c2) {
  return new vscode.Range(Math.max(0, l1 - 1), Math.max(0, c1 - 1), Math.max(0, l2 - 1), Math.max(0, c2 - 1));
}

function diagMessage(d) {
  if (d.code === 'test') return t('vs.test_failed', { msg: d.message });
  let msg = d.message + (d.label ? ' — ' + d.label : '');
  const e = d.explanation;
  if (e) {
    msg += '\n\n🦀 ' + e.title + '\n' + e.explain;
    if (e.fix) msg += '\n👉 ' + e.fix;
  }
  const helps = (d.notes || []).filter((n) => n.startsWith('help'));
  if (helps.length) msg += '\n\n' + helps.join('\n');
  return msg;
}

function applyResult(res) {
  compileDiags.clear();
  lastResults.clear();
  const byFile = new Map();
  const add = (d, forced) => {
    const file = d.abs_file || path.join(root, d.file);
    const range = toRange(d.line, d.col, d.end_line, d.end_col);
    const sev =
      forced !== undefined ? forced : d.severity === 'error' ? vscode.DiagnosticSeverity.Error : vscode.DiagnosticSeverity.Warning;
    const diag = new vscode.Diagnostic(range, diagMessage(d), sev);
    diag.source = 'Rouille';
    if (d.code && d.code !== 'test') {
      diag.code = /^E\d{4}$/.test(d.code)
        ? { value: d.code, target: vscode.Uri.parse('https://doc.rust-lang.org/error_codes/' + d.code + '.html') }
        : d.code;
    }
    const k = key(file);
    if (!byFile.has(k)) byFile.set(k, { uri: vscode.Uri.file(file), list: [] });
    byFile.get(k).list.push(diag);
    if (!lastResults.has(k)) lastResults.set(k, []);
    lastResults.get(k).push({ range, data: d });
  };
  (res.diagnostics || []).forEach((d) => add(d));
  (res.advice || []).forEach((d) => add(d, vscode.DiagnosticSeverity.Information));
  for (const { uri, list } of byFile.values()) compileDiags.set(uri, list);
}

async function celebrate(res) {
  const parts = [t('vs.success', { id: res.id })];
  if (res.xp_gained) parts.push('+' + res.xp_gained + ' XP ✨');
  if (res.level_up && res.stats) parts.push(t('vs.level_up', { n: res.stats.level, title: res.stats.level_title }));
  for (const b of res.new_badges || []) parts.push('🏅 ' + b.name);
  const actions = res.next ? [t('vs.next_btn')] : [];
  const pick = await vscode.window.showInformationMessage(parts.join('  ·  '), ...actions);
  if (pick && res.next) openExercise(res.next);
}

async function check(ex) {
  if (!ex) return vscode.window.showWarningMessage(t('vs.no_exercise'));
  if (checking) return;
  checking = true;
  statusItem.text = '$(sync~spin) ' + t('vs.checking', { id: ex.id });
  try {
    const res = await runCli(['check', ex.id]);
    applyResult(res);
    output.clear();
    output.appendLine('▶ ' + ex.id + ' — ' + res.status);
    if (res.tests_output) output.appendLine(res.tests_output);
    if (res.stats) stats = res.stats;
    if (res.status === 'success') {
      celebrate(res);
    } else if (res.status === 'test_failed') {
      const n = (res.failed_tests || []).length;
      vscode.window.setStatusBarMessage('🧪 ' + t('vs.tests_failed', { n }), 6000);
    } else if (res.status === 'timeout') {
      vscode.window.showWarningMessage(t('res.timeout'));
    } else {
      const n = (res.diagnostics || []).filter((d) => d.severity === 'error').length;
      vscode.window.setStatusBarMessage('❌ ' + t('vs.compile_errors', { n }), 6000);
    }
  } catch (e) {
    vscode.window.showErrorMessage(t('vs.cli_error', { msg: e.message }));
  } finally {
    checking = false;
    refreshAll();
  }
}

// ------------------------------------------------------------------ coach (lints pédagogiques en direct)

/** Remplace commentaires et contenus de chaînes par des espaces (positions conservées). */
function maskCode(text) {
  const out = text.split('');
  let i = 0;
  const n = text.length;
  const blank = (a, b) => {
    for (let k = a; k < b; k++) if (out[k] !== '\n') out[k] = ' ';
  };
  while (i < n) {
    const c = text[i];
    const c2 = text[i + 1];
    if (c === '/' && c2 === '/') {
      const end = text.indexOf('\n', i);
      const e = end < 0 ? n : end;
      blank(i, e);
      i = e;
    } else if (c === '/' && c2 === '*') {
      const end = text.indexOf('*/', i + 2);
      const e = end < 0 ? n : end + 2;
      blank(i, e);
      i = e;
    } else if (c === 'r' && (c2 === '"' || (c2 === '#' && /^r#+"/.test(text.slice(i, i + 10)))) && !/\w/.test(text[i - 1] || '')) {
      const hashes = (text.slice(i + 1).match(/^#*/) || [''])[0];
      const close = '"' + hashes;
      const startQ = i + 1 + hashes.length;
      const end = text.indexOf(close, startQ + 1);
      const e = end < 0 ? n : end + close.length;
      blank(startQ + 1, e - close.length);
      i = e;
    } else if (c === '"') {
      let j = i + 1;
      while (j < n && text[j] !== '"') j += text[j] === '\\' ? 2 : 1;
      blank(i + 1, j);
      i = j + 1;
    } else if (c === "'" && (text[i + 2] === "'" || (c2 === '\\' && text.indexOf("'", i + 2) - i < 12))) {
      const end = text.indexOf("'", i + 2);
      blank(i + 1, end);
      i = end + 1;
    } else {
      i++;
    }
  }
  return out.join('');
}

function lintDoc(doc) {
  if (!root || doc.languageId !== 'rust' || !isLearningFile(doc.uri.fsPath)) return;
  const cfg = vscode.workspace.getConfiguration('rouille');
  if (!cfg.get('coach', true)) return coachDiags.delete(doc.uri);
  const masked = maskCode(doc.getText());
  const testsAt = cfg.get('coachInTests', false) ? -1 : masked.indexOf('#[cfg(test)]');
  const diags = [];
  for (const rule of lints) {
    rule.re.lastIndex = 0;
    let m;
    while ((m = rule.re.exec(masked))) {
      if (m[0].length === 0) {
        rule.re.lastIndex++;
        continue;
      }
      if (testsAt >= 0 && m.index > testsAt) break;
      let start = m.index;
      let len = m[0].length;
      if (m.groups && m.groups.hl) {
        start += m[0].indexOf(m.groups.hl);
        len = m.groups.hl.length;
      }
      const range = new vscode.Range(doc.positionAt(start), doc.positionAt(start + len));
      const sev =
        rule.severity === 'warning'
          ? vscode.DiagnosticSeverity.Warning
          : rule.severity === 'hint'
            ? vscode.DiagnosticSeverity.Hint
            : vscode.DiagnosticSeverity.Information;
      const d = new vscode.Diagnostic(range, '🦀 ' + rule.message, sev);
      d.source = 'Rouille Coach';
      d.code = rule.id;
      diags.push(d);
    }
  }
  coachDiags.set(doc.uri, diags);
}

// ------------------------------------------------------------------ actions rapides

class QuickFixes {
  provideCodeActions(doc, range, context) {
    const actions = [];
    for (const diag of context.diagnostics) {
      if (diag.source === 'Rouille') {
        const entries = (lastResults.get(key(doc.uri.fsPath)) || []).filter((e) => e.range.isEqual(diag.range));
        for (const e of entries) {
          for (const s of e.data.suggestions || []) {
            const a = new vscode.CodeAction(t('vs.apply_suggestion', { msg: s.message }), vscode.CodeActionKind.QuickFix);
            a.edit = new vscode.WorkspaceEdit();
            a.edit.replace(vscode.Uri.file(path.join(root, s.file)), toRange(s.line, s.col, s.end_line, s.end_col), s.replacement);
            a.diagnostics = [diag];
            a.isPreferred = true;
            actions.push(a);
          }
          if (e.data.explanation) {
            const a = new vscode.CodeAction(t('vs.explain', { code: e.data.code }), vscode.CodeActionKind.QuickFix);
            a.command = { command: 'rouille.explain', title: '', arguments: [e.data.code] };
            a.diagnostics = [diag];
            actions.push(a);
          }
        }
      } else if (diag.source === 'Rouille Coach') {
        const rule = lints.find((l) => l.id === diag.code);
        if (rule && rule.fix) {
          const text = doc.getText(diag.range);
          const repl = text.replace(new RegExp(rule.fix.pattern), rule.fix.replacement);
          if (repl !== text) {
            const a = new vscode.CodeAction(t('vs.coach_fix', { fix: rule.fix.title || repl }), vscode.CodeActionKind.QuickFix);
            a.edit = new vscode.WorkspaceEdit();
            a.edit.replace(doc.uri, diag.range, repl);
            a.diagnostics = [diag];
            a.isPreferred = true;
            actions.push(a);
          }
        }
      }
    }
    return actions;
  }
}

// ------------------------------------------------------------------ CodeLens

class Lenses {
  constructor() {
    this.emitter = new vscode.EventEmitter();
    this.onDidChangeCodeLenses = this.emitter.event;
  }
  provideCodeLenses(doc) {
    if (!root) return [];
    const top = new vscode.Range(0, 0, 0, 0);
    if (key(doc.uri.fsPath) === key(arenaPath())) {
      return [
        new vscode.CodeLens(top, { title: '▶ ' + t('vs.lens.check_defi'), command: 'rouille.defiCheck' }),
        new vscode.CodeLens(top, { title: '⏹ ' + t('vs.lens.abandon'), command: 'rouille.defiAbandon' }),
      ];
    }
    const ex = exerciseForFile(doc.uri.fsPath);
    if (!ex) return [];
    const p = readProgress();
    const status = isDone(p, ex.id) ? '✅ ' + t('vs.lens.done') : '★'.repeat(ex.difficulty || 1) + ' ' + (ex.difficulty || 1) * 10 + ' XP';
    return [
      new vscode.CodeLens(top, { title: '▶ ' + t('vs.lens.check'), command: 'rouille.check', arguments: [ex.id] }),
      new vscode.CodeLens(top, { title: '💡 ' + t('vs.lens.hint'), command: 'rouille.hint', arguments: [ex.id] }),
      new vscode.CodeLens(top, { title: '📖 ' + t('vs.lens.lesson'), command: 'rouille.lesson', arguments: [ex.id] }),
      new vscode.CodeLens(top, { title: '🏳 ' + t('vs.lens.solution'), command: 'rouille.solution', arguments: [ex.id] }),
      new vscode.CodeLens(top, { title: status, command: '' }),
    ];
  }
}

// ------------------------------------------------------------------ arbre « Parcours »

class Parcours {
  constructor() {
    this.emitter = new vscode.EventEmitter();
    this.onDidChangeTreeData = this.emitter.event;
  }
  refresh() {
    this.emitter.fire();
  }
  getTreeItem(el) {
    return el;
  }
  getChildren(el) {
    if (!root) return [];
    const p = readProgress();
    const next = allExercises().find((e) => !isDone(p, e.id));
    if (!el) {
      const items = course.chapters.map((ch) => {
        const exs = ch.exercises || [];
        const done = exs.filter((e) => isDone(p, e.id)).length;
        const allDone = exs.length > 0 && done === exs.length;
        const hasNext = next && exs.some((e) => e.id === next.id);
        const it = new vscode.TreeItem(
          (ch.emoji || '🦀') + ' ' + ch.title,
          hasNext ? vscode.TreeItemCollapsibleState.Expanded : vscode.TreeItemCollapsibleState.Collapsed
        );
        it.description = (allDone ? '✅ ' : '') + done + '/' + exs.length;
        it.chapter = ch;
        it.contextValue = 'chapter';
        return it;
      });
      if ((course.defis || []).length) {
        const it = new vscode.TreeItem('⏱️ ' + t('defi.title'), vscode.TreeItemCollapsibleState.Collapsed);
        it.defis = true;
        items.push(it);
      }
      return items;
    }
    if (el.defis) {
      return course.defis.map((d) => {
        const best = p.defis && p.defis[d.id] && p.defis[d.id].best;
        const it = new vscode.TreeItem(d.title);
        it.description = '★'.repeat(d.difficulty || 1) + (best !== undefined ? '  🏆 ' + fmtTime(best) : '  ⏳ ' + fmtTime(d.time));
        it.tooltip = d.description;
        it.iconPath = new vscode.ThemeIcon(best !== undefined ? 'pass-filled' : 'watch');
        it.command = { command: 'rouille.defiStart', title: '', arguments: [d.id] };
        return it;
      });
    }
    if (el.chapter) {
      const items = [];
      if (el.chapter.lesson) {
        const it = new vscode.TreeItem(t('vs.lesson_item'));
        it.iconPath = new vscode.ThemeIcon('book');
        it.command = { command: 'rouille.lesson', title: '', arguments: [null, el.chapter.id] };
        items.push(it);
      }
      for (const e of el.chapter.exercises || []) {
        const done = isDone(p, e.id);
        const it = new vscode.TreeItem(e.title || e.id);
        it.description = '★'.repeat(e.difficulty || 1);
        it.tooltip = e.id + ' — ' + e.file;
        it.iconPath = done
          ? new vscode.ThemeIcon('pass-filled', new vscode.ThemeColor('testing.iconPassed'))
          : next && next.id === e.id
            ? new vscode.ThemeIcon('arrow-right', new vscode.ThemeColor('charts.orange'))
            : new vscode.ThemeIcon('circle-large-outline');
        it.command = { command: 'rouille.open', title: '', arguments: [e.id] };
        items.push(it);
      }
      return items;
    }
    return [];
  }
}

function fmtTime(s) {
  s = Math.max(0, Math.floor(s));
  return Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0');
}

// ------------------------------------------------------------------ commandes

async function openExercise(id) {
  const ex = exById(id);
  if (!ex) return;
  await openFile(path.join(root, ex.file));
}

async function showLesson(exId, chapterId) {
  const chId = chapterId || (exId && exById(exId) && exById(exId).chapter) || (currentExercise() || {}).chapter;
  const ch = course.chapters.find((c) => c.id === chId);
  if (!ch || !ch.lesson) return;
  const uri = vscode.Uri.file(path.join(course.lessonDir, ch.lesson));
  await vscode.commands.executeCommand('markdown.showPreviewToSide', uri);
}

async function showHint(id) {
  const ex = id ? exById(id) : currentExercise();
  if (!ex) return;
  try {
    const r = await runCli(['hint', ex.id]);
    vscode.window.showInformationMessage('💡 ' + r.hint, { modal: false });
  } catch (e) {
    vscode.window.showErrorMessage(e.message);
  }
}

async function showSolution(id) {
  const ex = id ? exById(id) : currentExercise();
  if (!ex) return;
  const yes = t('vs.solution_yes');
  const pick = await vscode.window.showWarningMessage(t('vs.solution_confirm'), { modal: true }, yes);
  if (pick !== yes) return;
  try {
    const r = await runCli(['solution', ex.id]);
    await openFile(r.abs_file, vscode.ViewColumn.Beside);
  } catch (e) {
    vscode.window.showErrorMessage(e.message);
  }
}

async function resetExercise(id) {
  const ex = id ? exById(id) : currentExercise();
  if (!ex) return;
  const yes = t('vs.reset_yes');
  const pick = await vscode.window.showWarningMessage(t('vs.reset_confirm', { file: ex.file }), { modal: true }, yes);
  if (pick !== yes) return;
  cp.execFile('git', ['checkout', '--', ex.file], { cwd: root }, (err) => {
    if (err) vscode.window.showErrorMessage(err.message);
    else vscode.window.showInformationMessage(t('reset.ok', { file: ex.file }));
  });
}

async function showStats() {
  try {
    stats = await runCli(['stats']);
  } catch (_) { /* garde l'ancien */ }
  if (!stats) return;
  const badges = (stats.badges || []).map((b) => (b.unlocked ? '🏅 ' : '🔒 ') + b.name + ' — ' + b.desc).join('\n');
  const detail =
    stats.xp + ' XP' + (stats.next_xp ? ' / ' + stats.next_xp : '') + '\n' +
    t('stats.done', { done: stats.done, total: stats.total }) + '   🔥 ' + t('stats.streak', { n: stats.streak }) +
    '\n\n' + badges;
  vscode.window.showInformationMessage('🦀 ' + t('level') + ' ' + stats.level + ' — ' + stats.level_title, { modal: true, detail });
}

function explain(code) {
  const e = errorsDb[code];
  if (!e) return vscode.window.showInformationMessage(t('explain.unknown', { code }));
  vscode.window.showInformationMessage('🦀 [' + code + '] ' + e.title, { modal: true, detail: e.explain + (e.fix ? '\n\n👉 ' + e.fix : '') });
}

async function openSite() {
  const online = accountCfg.siteUrl;
  if (online) {
    const pick = await vscode.window.showQuickPick([
      { label: '$(globe) ' + t('vs.site_online'), detail: t('vs.site_online_detail'), v: 'online' },
      { label: '$(terminal) ' + t('vs.site_local'), detail: t('vs.site_local_detail'), v: 'local' },
    ]);
    if (!pick) return;
    if (pick.v === 'online') return vscode.env.openExternal(vscode.Uri.parse(online));
  }
  const term = vscode.window.terminals.find((x) => x.name === 'Rouille Academy — site') ||
    vscode.window.createTerminal({ name: 'Rouille Academy — site', cwd: root });
  term.show(true);
  term.sendText('cargo rouille site');
}

// ------------------------------------------------------------------ compte (GitHub ou Discord, via Supabase)

let acct = null;
let accountCfg = { url: '', key: '', siteUrl: '' };
let acctItem = null;
let extId = 'rouille-academy.rouille-academy';
let syncing = null;
let syncAgain = false;
let syncTimer = null;
let lastFocusSync = 0;

/** Projet Supabase : site/config.js du dépôt, sinon config.js du site en ligne (rempli par la CI). */
async function loadAccountConfig() {
  const file = A.readConfigFile(root);
  if (file.url && file.key) return file;
  if (file.siteUrl) {
    try {
      const r = await A.request('GET', new URL('config.js', file.siteUrl).toString(), { timeout: 8000 });
      if (r.status === 200) {
        const remote = A.parseConfig(r.text);
        if (remote.url && remote.key) return Object.assign(remote, { siteUrl: file.siteUrl });
      }
    } catch (e) {
      output.appendLine('[compte] config en ligne illisible : ' + e.message);
    }
  }
  return file;
}

function updateAccountItem() {
  if (!acctItem) return;
  if (!acct || !acct.enabled) return acctItem.hide();
  if (acct.user) {
    acctItem.text = (syncing ? '$(sync~spin) ' : '$(cloud) ') + acct.name;
    acctItem.tooltip = t('vs.account_as', { name: acct.name }) + ' (' + acct.provider + ')';
  } else {
    acctItem.text = '$(account) ' + t('site.login');
    acctItem.tooltip = t('vs.account_out');
  }
  acctItem.show();
}

async function login() {
  if (!acct || !acct.enabled) return vscode.window.showInformationMessage(t('vs.account_off'));
  const pick = await vscode.window.showQuickPick(
    [
      { label: '$(github) ' + t('site.login_github'), v: 'github' },
      { label: '$(comment-discussion) ' + t('site.login_discord'), v: 'discord' },
    ],
    { placeHolder: t('vs.account_pick', { host: acct.host }) }
  );
  if (!pick) return;
  // Adresse de retour exacte, telle qu'autorisée dans Supabase (Redirect URLs). Sur un poste local, on évite
  // asExternalUri : il y ajoute « ?windowId=… » et Supabase, ne la reconnaissant plus, renvoie vers le site.
  let back = vscode.env.uriScheme + '://' + extId + '/auth';
  if (vscode.env.remoteName || (vscode.UIKind && vscode.env.uiKind === vscode.UIKind.Web)) {
    back = (await vscode.env.asExternalUri(vscode.Uri.parse(back))).toString(true);
  }
  output.appendLine('[compte] connexion ' + pick.v + ', retour attendu : ' + back);
  const url = acct.beginLogin(pick.v, back);
  // Chaîne et non Uri : Uri.parse réencoderait la requête (redirect_to, code_challenge).
  await vscode.env.openExternal(url);
  vscode.window.showInformationMessage(t('vs.account_wait'));
}

async function finishLogin(query) {
  try {
    await acct.finishLogin(query);
    updateAccountItem();
    vscode.window.showInformationMessage(t('vs.account_ok', { name: acct.name }));
    await syncNow(true);
  } catch (e) {
    output.appendLine('[compte] ' + e.message);
    vscode.window.showErrorMessage(t('vs.account_fail', { msg: e.message }));
  }
}

async function logout() {
  if (!acct) return;
  await acct.logout();
  updateAccountItem();
  vscode.window.showInformationMessage(t('vs.account_bye'));
}

async function accountMenu() {
  if (!acct || !acct.enabled) return vscode.window.showInformationMessage(t('vs.account_off'));
  if (!acct.user) return login();
  const pick = await vscode.window.showQuickPick(
    [
      { label: '$(sync) ' + t('vs.account_sync'), v: 'sync' },
      { label: '$(globe) ' + t('vs.site_online'), v: 'site' },
      { label: '$(sign-out) ' + t('vs.account_logout'), v: 'logout' },
    ],
    { placeHolder: t('vs.account_as', { name: acct.name }) }
  );
  if (!pick) return;
  if (pick.v === 'sync') return syncNow(false);
  if (pick.v === 'site' && accountCfg.siteUrl) return vscode.env.openExternal(vscode.Uri.parse(accountCfg.siteUrl));
  if (pick.v === 'logout') return logout();
}

/** Fusionne .rouille/progress.json et le compte, dans les deux sens. Une seule synchro à la fois. */
async function syncNow(quiet) {
  if (!acct || !acct.user) {
    if (!quiet) return login();
    return;
  }
  if (syncing) {
    syncAgain = true;
    return syncing;
  }
  syncing = (async () => {
    updateAccountItem();
    try {
      const r = await acct.sync(path.join(root, '.rouille', 'progress.json'), course);
      if (r.pulled) runCli(['stats']).then((s) => { stats = s; refreshAll(); }).catch(() => refreshAll());
      if (!quiet) vscode.window.setStatusBarMessage('$(check) ' + t('vs.account_synced'), 4000);
    } catch (e) {
      output.appendLine('[compte] ' + e.message);
      if (e.gone) vscode.window.showWarningMessage(t('vs.account_gone'));
      else if (e.status === 401) vscode.window.showWarningMessage(t('vs.account_expired'));
      else if (!quiet) vscode.window.showWarningMessage(t('vs.account_sync_fail', { msg: e.message }));
    }
  })();
  try {
    await syncing;
  } finally {
    syncing = null;
    updateAccountItem();
  }
  if (syncAgain) {
    syncAgain = false;
    return syncNow(true);
  }
}

function scheduleSync() {
  if (!acct || !acct.user) return;
  clearTimeout(syncTimer);
  syncTimer = setTimeout(() => syncNow(true), 2000);
}

async function setupAccount(context) {
  if (context.extension && context.extension.id) extId = context.extension.id;
  accountCfg = await loadAccountConfig();
  acct = new A.Account(accountCfg, context.secrets);
  updateAccountItem();
  if (!acct.enabled) return;
  try {
    if (await acct.restore()) {
      updateAccountItem();
      await syncNow(true);
    }
  } catch (e) {
    output.appendLine('[compte] ' + e.message);
  }
  updateAccountItem();
}

// ------------------------------------------------------------------ défis

async function defiStart(id) {
  if (!id) {
    const p = readProgress();
    const pick = await vscode.window.showQuickPick(
      (course.defis || []).map((d) => ({
        label: d.title,
        description: '★'.repeat(d.difficulty || 1) + '  ⏳ ' + fmtTime(d.time),
        detail: d.description,
        id: d.id,
        picked: !!(p.defis && p.defis[d.id]),
      })),
      { placeHolder: t('vs.defi_pick') }
    );
    if (!pick) return;
    id = pick.id;
  }
  try {
    const r = await runCli(['defi', 'start', id]);
    await openFile(r.file);
    startDefiTimer(r.title, r.start, r.time);
    vscode.window.showInformationMessage('⏱️ ' + t('vs.defi_go', { title: r.title, time: fmtTime(r.time) }));
  } catch (e) {
    vscode.window.showErrorMessage(e.message);
  }
}

function startDefiTimer(title, start, limit) {
  stopDefiTimer();
  const tick = () => {
    const el = Math.floor(Date.now() / 1000) - start;
    const rem = limit - el;
    defiItem.text = rem >= 0 ? '$(watch) ' + fmtTime(rem) : '$(warning) +' + fmtTime(-rem);
    defiItem.tooltip = title;
    defiItem.backgroundColor = rem < 30 ? new vscode.ThemeColor('statusBarItem.warningBackground') : undefined;
  };
  tick();
  defiItem.show();
  defiTimer = setInterval(tick, 1000);
}

function stopDefiTimer() {
  if (defiTimer) clearInterval(defiTimer);
  defiTimer = null;
  if (defiItem) defiItem.hide();
}

async function defiCheck() {
  if (checking) return;
  checking = true;
  try {
    const r = await runCli(['defi', 'check']);
    applyResult(r);
    if (r.status === 'success') {
      stopDefiTimer();
      const msg = [t(r.in_time ? 'defi.win' : 'defi.late', { time: fmtTime(r.elapsed) })];
      if (r.record) msg.push(t('defi.record'));
      if (r.xp_gained) msg.push('+' + r.xp_gained + ' XP ✨');
      for (const b of r.new_badges || []) msg.push('🏅 ' + b.name);
      vscode.window.showInformationMessage(msg.join('  ·  '));
    }
  } catch (e) {
    vscode.window.showErrorMessage(e.message);
  } finally {
    checking = false;
    refreshAll();
  }
}

async function defiAbandon() {
  try {
    await runCli(['defi', 'abandon']);
  } catch (_) { /* rien */ }
  stopDefiTimer();
  compileDiags.clear();
}

// ------------------------------------------------------------------ état général

function updateStatus() {
  if (!statusItem) return;
  if (!stats) {
    statusItem.text = '🦀 Rouille Academy';
  } else {
    statusItem.text = '🦀 ' + t('vs.status', { level: stats.level, xp: stats.xp }) + (stats.streak ? '  🔥' + stats.streak : '');
    statusItem.tooltip = stats.level_title + ' — ' + t('stats.done', { done: stats.done, total: stats.total });
  }
}

let lenses;
function refreshAll() {
  if (tree) tree.refresh();
  if (lenses) lenses.emitter.fire();
  updateStatus();
  const ed = vscode.window.activeTextEditor;
  vscode.commands.executeCommand('setContext', 'rouille.isExercise', !!(ed && exerciseForFile(ed.document.uri.fsPath)));
}

// Liens du site : vscode://rouille-academy.rouille-academy/open?ex=<exercice>
// Hors du projet, on propose de le récupérer ; l'exercice s'ouvrira dans la fenêtre du projet.
const REPO_GIT = 'https://github.com/Mathildeuh/rouille-academy.git';
const PENDING_OPEN = 'rouille.pendingOpen';
const OPEN_TTL = 30 * 60 * 1000;

async function handleOpenUri(context, query) {
  const id = new URLSearchParams(String(query || '')).get('ex') || '';
  if (!/^[A-Za-z0-9_-]{1,64}$/.test(id)) return;
  if (root) {
    if (exById(id)) await openExercise(id);
    else vscode.window.showWarningMessage(t('vs.open_unknown', { id }));
    return;
  }
  await context.globalState.update(PENDING_OPEN, { id, until: Date.now() + OPEN_TTL });
  // Hors du projet, ui.json n'est pas lisible : ces trois textes suivent la langue de VS Code.
  const fr = String(vscode.env.language || '').startsWith('fr');
  const clone = fr ? 'Récupérer le projet' : 'Get the project';
  const folder = fr ? 'Ouvrir le dossier' : 'Open folder';
  const pick = await vscode.window.showInformationMessage(
    fr ? 'Rouille Academy : ouvre le dossier du projet pour faire cet exercice. Pas encore de copie ? VS Code peut la télécharger (Git nécessaire).'
      : 'Rouille Academy: open the project folder to do this exercise. No copy yet? VS Code can download it (Git required).',
    clone, folder);
  if (pick === clone) await vscode.commands.executeCommand('git.clone', REPO_GIT);
  else if (pick === folder) await vscode.commands.executeCommand('vscode.openFolder');
}

async function openPendingExercise(context) {
  const p = context.globalState.get(PENDING_OPEN);
  if (!p) return;
  await context.globalState.update(PENDING_OPEN, undefined);
  if (p && typeof p.id === 'string' && Date.now() < Number(p.until) && exById(p.id)) await openExercise(p.id);
}

function activate(context) {
  // Le gestionnaire de liens existe même hors du projet, pour pouvoir proposer de le récupérer.
  context.subscriptions.push(vscode.window.registerUriHandler({
    handleUri(uri) {
      if (uri.path === '/auth' && acct) finishLogin(uri.query);
      else if (uri.path === '/open') handleOpenUri(context, uri.query);
    },
  }));
  root = findRoot();
  if (!root) return;
  loadCourse();

  compileDiags = vscode.languages.createDiagnosticCollection('rouille');
  coachDiags = vscode.languages.createDiagnosticCollection('rouille-coach');
  output = vscode.window.createOutputChannel('Rouille Academy');
  statusItem = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Left, 100);
  statusItem.command = 'rouille.stats';
  statusItem.show();
  defiItem = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Left, 99);
  defiItem.command = 'rouille.defiCheck';
  acctItem = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Left, 98);
  acctItem.command = 'rouille.account';
  tree = new Parcours();
  lenses = new Lenses();

  const sel = { language: 'rust', scheme: 'file' };
  const reg = (id, fn) => context.subscriptions.push(vscode.commands.registerCommand(id, fn));
  reg('rouille.check', (id) => check(typeof id === 'string' ? exById(id) : currentExercise()));
  reg('rouille.hint', (id) => showHint(typeof id === 'string' ? id : null));
  reg('rouille.solution', (id) => showSolution(typeof id === 'string' ? id : null));
  reg('rouille.lesson', (id, ch) => showLesson(typeof id === 'string' ? id : null, ch));
  reg('rouille.next', () => {
    const p = readProgress();
    const n = allExercises().find((e) => !isDone(p, e.id));
    if (n) openExercise(n.id);
    else vscode.window.showInformationMessage(t('all_done'));
  });
  reg('rouille.open', (id) => openExercise(id));
  reg('rouille.reset', (id) => resetExercise(typeof id === 'string' ? id : null));
  reg('rouille.stats', showStats);
  reg('rouille.explain', explain);
  reg('rouille.openSite', openSite);
  reg('rouille.defiStart', (id) => defiStart(typeof id === 'string' ? id : null));
  reg('rouille.defiCheck', defiCheck);
  reg('rouille.defiAbandon', defiAbandon);
  reg('rouille.login', login);
  reg('rouille.logout', logout);
  reg('rouille.sync', () => syncNow(false));
  reg('rouille.account', accountMenu);
  reg('rouille.refresh', () => {
    loadCourse();
    vscode.workspace.textDocuments.forEach(lintDoc);
    refreshAll();
  });

  context.subscriptions.push(
    compileDiags,
    coachDiags,
    output,
    statusItem,
    defiItem,
    acctItem,
    // De retour dans VS Code (après des exercices sur le site, par exemple) : récupère la progression du compte.
    vscode.window.onDidChangeWindowState((w) => {
      if (!w.focused || !acct || !acct.enabled || Date.now() - lastFocusSync < 60000) return;
      lastFocusSync = Date.now();
      if (acct.user) syncNow(true);
      else acct.restore().then((ok) => ok && syncNow(true), () => {}).finally(updateAccountItem);
    }),
    vscode.window.registerTreeDataProvider('rouilleParcours', tree),
    vscode.languages.registerCodeActionsProvider(sel, new QuickFixes(), {
      providedCodeActionKinds: [vscode.CodeActionKind.QuickFix],
    }),
    vscode.languages.registerCodeLensProvider(sel, lenses),
    vscode.workspace.onDidSaveTextDocument((doc) => {
      if (!vscode.workspace.getConfiguration('rouille').get('checkOnSave', true)) return;
      if (key(doc.uri.fsPath) === key(arenaPath())) return defiCheck();
      const ex = exerciseForFile(doc.uri.fsPath);
      if (ex) check(ex);
    }),
    vscode.workspace.onDidOpenTextDocument(lintDoc),
    vscode.workspace.onDidCloseTextDocument((d) => coachDiags.delete(d.uri))
  );

  let lintTimer = null;
  context.subscriptions.push(
    vscode.workspace.onDidChangeTextDocument((e) => {
      clearTimeout(lintTimer);
      lintTimer = setTimeout(() => lintDoc(e.document), 300);
    }),
    vscode.window.onDidChangeActiveTextEditor(() => refreshAll())
  );

  // Rafraîchit l'arbre quand la progression change (CLI dans un terminal, site, etc.).
  const watcher = vscode.workspace.createFileSystemWatcher(new vscode.RelativePattern(root, '.rouille/progress.json'));
  const onProgress = () => {
    runCli(['stats']).then((s) => { stats = s; refreshAll(); }).catch(() => refreshAll());
    scheduleSync();
  };
  watcher.onDidChange(onProgress);
  watcher.onDidCreate(onProgress);
  context.subscriptions.push(watcher);

  vscode.workspace.textDocuments.forEach(lintDoc);
  refreshAll();
  setupAccount(context).catch((e) => output.appendLine('[compte] ' + e.message));
  openPendingExercise(context).catch(() => {});

  // Première compilation de la CLI (peut prendre quelques secondes).
  vscode.window.withProgress(
    { location: vscode.ProgressLocation.Window, title: t('vs.preparing') },
    () =>
      runCli(['stats'])
        .then((s) => {
          stats = s;
          refreshAll();
          // Reprend un défi en cours.
          const p = s.progress || {};
          if (p.defi_active) {
            const d = (course.defis || []).find((x) => x.id === p.defi_active.id);
            if (d) startDefiTimer(d.title, p.defi_active.start, d.time);
          }
          if (!s.done && !context.globalState.get('rouille.welcomed')) {
            context.globalState.update('rouille.welcomed', true);
            const go = t('vs.welcome_go');
            vscode.window.showInformationMessage(t('vs.welcome'), go).then((pick) => {
              if (pick === go) {
                vscode.commands.executeCommand('rouille.next');
                vscode.commands.executeCommand('workbench.view.extension.rouille');
              }
            });
          }
        })
        .catch((e) => {
          output.appendLine(e.message);
          vscode.window.showWarningMessage(t('vs.cli_error', { msg: e.message.slice(0, 300) }));
        })
  );
}

function deactivate() {
  stopDefiTimer();
  clearTimeout(syncTimer);
}

module.exports = { activate, deactivate };
