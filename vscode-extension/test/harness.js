// Banc d'essai de l'extension : un faux module `vscode` + scénarios réels contre le dépôt et la CLI.
// Usage : node vscode-extension/test/harness.js   (depuis la racine du dépôt ; lance `cargo rouille`).
'use strict';
const Module = require('module');
const path = require('path');
const fs = require('fs');
const ROOT = path.resolve(process.argv[2] || path.join(__dirname, '..', '..'));
const EXT = path.join(ROOT, 'vscode-extension');

class Position { constructor(l, c) { this.line = l; this.character = c; } }
class Range {
  constructor(a, b, c, d) {
    if (a instanceof Position) { this.start = a; this.end = b; } else { this.start = new Position(a, b); this.end = new Position(c, d); }
  }
  isEqual(o) { return this.start.line === o.start.line && this.start.character === o.start.character && this.end.line === o.end.line && this.end.character === o.end.character; }
}
const Uri = { file: (p) => ({ fsPath: path.normalize(p), scheme: 'file', toString: () => 'file://' + p }), parse: (s) => ({ toString: () => s }) };
class Diagnostic { constructor(range, message, severity) { Object.assign(this, { range, message, severity }); } }
class EventEmitter { constructor() { this.l = []; this.event = (f) => { this.l.push(f); return { dispose() {} }; }; } fire(x) { this.l.forEach((f) => f(x)); } }
class TreeItem { constructor(label, state) { this.label = label; this.collapsibleState = state; } }
class CodeAction { constructor(title, kind) { this.title = title; this.kind = kind; } }
class WorkspaceEdit { constructor() { this.edits = []; } replace(uri, range, text) { this.edits.push({ uri, range, text }); } }
class CodeLens { constructor(range, command) { this.range = range; this.command = command; } }
const collections = {};
const commands = {};
const messages = [];
const disp = { dispose() {} };
const ev = () => () => disp;
const statusItems = [];

const vscode = {
  Position, Range, Uri, Diagnostic, EventEmitter, TreeItem, CodeAction, WorkspaceEdit, CodeLens,
  ThemeIcon: class { constructor(id, color) { this.id = id; this.color = color; } },
  ThemeColor: class { constructor(id) { this.id = id; } },
  RelativePattern: class { constructor(b, p) { this.base = b; this.pattern = p; } },
  DiagnosticSeverity: { Error: 0, Warning: 1, Information: 2, Hint: 3 },
  TreeItemCollapsibleState: { None: 0, Collapsed: 1, Expanded: 2 },
  StatusBarAlignment: { Left: 1, Right: 2 },
  CodeActionKind: { QuickFix: 'quickfix' },
  ViewColumn: { One: 1, Beside: -2 },
  ProgressLocation: { Window: 10 },
  commands: {
    registerCommand: (id, fn) => { commands[id] = fn; return disp; },
    executeCommand: async (id, ...a) => (commands[id] ? commands[id](...a) : undefined),
  },
  languages: {
    createDiagnosticCollection: (name) => {
      const m = new Map();
      const c = { name, set: (u, l) => m.set(u.fsPath.toLowerCase(), l), delete: (u) => m.delete(u.fsPath.toLowerCase()), clear: () => m.clear(), get: (u) => m.get(u.fsPath.toLowerCase()), map: m, dispose() {} };
      collections[name] = c;
      return c;
    },
    registerCodeActionsProvider: (sel, p) => { vscode._quick = p; return disp; },
    registerCodeLensProvider: (sel, p) => { vscode._lens = p; return disp; },
  },
  window: {
    showInformationMessage: async (m, ...a) => { messages.push(['info', m, a]); return undefined; },
    showWarningMessage: async (m, ...a) => { messages.push(['warn', m, a]); return undefined; },
    showErrorMessage: async (m, ...a) => { messages.push(['error', m, a]); return undefined; },
    setStatusBarMessage: (m) => { messages.push(['status', m]); return disp; },
    createStatusBarItem: () => { const s = { show() {}, hide() {}, dispose() {}, text: '' }; statusItems.push(s); return s; },
    createOutputChannel: () => ({ lines: [], appendLine(l) { this.lines.push(l); }, clear() { this.lines = []; }, show() {}, dispose() {} }),
    registerTreeDataProvider: (id, p) => { vscode._tree = p; return disp; },
    withProgress: (o, f) => f(),
    onDidChangeActiveTextEditor: ev(),
    activeTextEditor: undefined,
    terminals: [],
    createTerminal: () => ({ show() {}, sendText() {} }),
    showTextDocument: async (d) => ({ document: d }),
    showQuickPick: async () => undefined,
    registerUriHandler: (h) => { vscode._uri = h; return disp; },
    onDidChangeWindowState: ev(),
  },
  workspace: {
    workspaceFolders: [{ uri: Uri.file(ROOT) }],
    getConfiguration: () => ({ get: (k, d) => d }),
    onDidSaveTextDocument: (f) => { vscode._onSave = f; return disp; },
    onDidOpenTextDocument: ev(), onDidCloseTextDocument: ev(), onDidChangeTextDocument: ev(),
    createFileSystemWatcher: () => ({ onDidChange: ev(), onDidCreate: ev(), dispose() {} }),
    textDocuments: [],
    openTextDocument: async (p) => { const f = typeof p === 'string' ? p : p.fsPath; vscode._opened = f; return doc(f); },
  },
  env: { openExternal: async () => true, uriScheme: 'vscode', asExternalUri: async (u) => u },
};

function doc(file, text) {
  text = text !== undefined ? text : fs.readFileSync(file, 'utf8');
  const lines = text.split('\n');
  const offsetAt = (p) => lines.slice(0, p.line).reduce((s, l) => s + l.length + 1, 0) + p.character;
  return {
    uri: Uri.file(file), languageId: 'rust', fileName: file,
    getText: (r) => (r ? text.slice(offsetAt(r.start), offsetAt(r.end)) : text),
    positionAt: (o) => { const before = text.slice(0, o).split('\n'); return new Position(before.length - 1, before[before.length - 1].length); },
  };
}

const origResolve = Module._resolveFilename;
Module._resolveFilename = function (req, ...rest) { return req === 'vscode' ? 'vscode' : origResolve.call(this, req, ...rest); };
require.cache.vscode = { id: 'vscode', filename: 'vscode', loaded: true, exports: vscode };

let failures = 0;
const ok = (cond, msg) => { console.log((cond ? '  ✅ ' : '  ❌ ') + msg); if (!cond) failures++; };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

(async () => {
  const ext = require(path.join(EXT, 'extension.js'));
  const secrets = new Map();
  const ctx = {
    subscriptions: [],
    globalState: { get: () => true, update: async () => {} },
    secrets: { get: async (k) => secrets.get(k), store: async (k, v) => { secrets.set(k, v); }, delete: async (k) => { secrets.delete(k); } },
    extension: { id: 'rouille-academy.rouille-academy' },
  };
  ext.activate(ctx);
  await sleep(3000);

  console.log('▶ Activation & commandes');
  const pkg = JSON.parse(fs.readFileSync(path.join(EXT, 'package.json'), 'utf8'));
  const declared = pkg.contributes.commands.map((c) => c.command);
  for (const c of declared) ok(commands[c], 'commande enregistrée : ' + c);
  const menuCmds = Object.values(pkg.contributes.menus || {}).flat().map((m) => m.command);
  for (const c of new Set(menuCmds)) ok(commands[c], 'commande de menu existante : ' + c);
  for (const kb of pkg.contributes.keybindings || []) ok(commands[kb.command], 'raccourci → ' + kb.command);
  const nls = JSON.parse(fs.readFileSync(path.join(EXT, 'package.nls.json'), 'utf8'));
  const refs = JSON.stringify(pkg).match(/%[\w.]+%/g) || [];
  for (const r of new Set(refs)) ok(nls[r.slice(1, -1)] !== undefined, 'nls ' + r);
  ok(statusItems[0].text && !/undefined/.test(statusItems[0].text), 'barre d\'état : ' + statusItems[0].text);

  ok(vscode._uri && typeof vscode._uri.handleUri === 'function', 'retour de connexion (vscode://…/auth) enregistré');
  messages.length = 0;
  vscode._uri.handleUri({ path: '/auth', query: 'code=vole123' });
  await sleep(50);
  ok(!secrets.size && messages.some((m) => m[0] === 'error' && /aucune connexion en cours/.test(m[1])), 'retour de connexion non sollicité refusé');

  vscode._opened = null;
  vscode._uri.handleUri({ path: '/open', query: 'ex=variables2' });
  await sleep(50);
  ok(vscode._opened && /variables2\.rs$/.test(vscode._opened), 'lien du site (vscode://…/open?ex=variables2) : exercice ouvert');
  vscode._opened = null;
  vscode._uri.handleUri({ path: '/open', query: 'ex=../../etc/passwd' });
  await sleep(50);
  ok(!vscode._opened, 'lien avec un identifiant douteux ignoré');

  console.log('▶ Arbre « Parcours »');
  const course = JSON.parse(fs.readFileSync(path.join(ROOT, 'course', 'fr', 'course.json'), 'utf8'));
  const top = vscode._tree.getChildren();
  ok(top.length === course.chapters.length + 1, top.length + ' nœuds (' + course.chapters.length + ' chapitres + défis)');
  const ch1 = vscode._tree.getChildren(top[0]);
  const n1 = course.chapters[0].exercises.length;
  ok(ch1.length === n1 + 1 && ch1[1].command.command === 'rouille.open', 'chapitre 1 : leçon + ' + n1 + ' exercices');
  ok(vscode._tree.getChildren(top[top.length - 1]).length === course.defis.length, course.defis.length + ' défis');

  console.log('▶ CodeLens');
  const v1 = path.join(ROOT, 'exercises', '01_variables', 'variables1.rs');
  const lenses = vscode._lens.provideCodeLenses(doc(v1));
  ok(lenses.length === 5, lenses.map((l) => l.command.title).join(' | '));

  console.log('▶ Coach en direct');
  const sample = 'fn f(s: &String, v: &Vec<i32>) -> bool {\n    let n = "x.unwrap()".len();\n    if v.len() == 0 { return true; }\n    v.get(0).unwrap() == &1\n}\n';
  const fake = path.join(ROOT, 'exercises', '01_variables', 'coach_test.rs');
  const cd = doc(fake, sample);
  // lintDoc est appelé via onDidOpenTextDocument : on passe par refresh avec ce document ouvert.
  vscode.workspace.textDocuments = [cd];
  await commands['rouille.refresh']();
  const coach = collections['rouille-coach'].get(cd.uri) || [];
  const ids = coach.map((d) => String(d.code).replace('coach::', ''));
  console.log('    règles déclenchées : ' + ids.join(', '));
  ok(ids.includes('string_param') && ids.includes('vec_param') && ids.includes('len_zero') && ids.includes('unwrap'), 'string_param, vec_param, len_zero, unwrap détectés');
  ok(coach.filter((d) => d.code === 'coach::unwrap').length === 1, 'unwrap dans une chaîne ignoré (masquage)');
  for (const d of coach.filter((x) => ['string_param', 'vec_param', 'len_zero'].includes(String(x.code).replace('coach::', '')))) {
    const acts = vscode._quick.provideCodeActions(cd, d.range, { diagnostics: [d] });
    const e = acts[0] && acts[0].edit && acts[0].edit.edits[0];
    ok(e, d.code + ' : « ' + cd.getText(d.range) + ' » → « ' + (e && e.text) + ' »');
  }
  vscode.workspace.textDocuments = [];

  console.log('▶ Sauvegarde → vérification par la CLI (variables1, cassé)');
  vscode._onSave(doc(v1));
  for (let i = 0; i < 120 && !collections.rouille.get(Uri.file(v1)); i++) await sleep(500);
  const diags = collections.rouille.get(Uri.file(v1)) || [];
  ok(diags.length >= 1 && diags[0].severity === 0, diags.length + ' erreur(s) sur le fichier');
  ok(diags[0] && /Ferris|🦀/.test(diags[0].message), 'explication en français : ' + (diags[0] && diags[0].message.split('\n')[2]));
  ok(diags[0] && diags[0].code && diags[0].code.value === 'E0425', 'code E0425 avec lien doc');
  const acts = diags[0] ? vscode._quick.provideCodeActions(doc(v1), diags[0].range, { diagnostics: [diags[0]] }) : [];
  const fix = acts.find((a) => a.edit);
  ok(fix && fix.edit.edits[0].text.includes('let'), 'correction rapide : ' + (fix && fix.title + ' → ' + JSON.stringify(fix.edit.edits[0].text)));
  ok(acts.some((a) => a.command && a.command.command === 'rouille.explain'), 'action « expliquer l\'erreur »');

  console.log('▶ Sauvegarde d\'un exercice où les tests échouent (boucles1)');
  messages.length = 0;
  vscode._onSave(doc(path.join(ROOT, 'exercises', '04_controle', 'boucles1.rs')));
  for (let i = 0; i < 120 && !messages.some((m) => m[0] === 'status'); i++) await sleep(500);
  ok(messages.some((m) => m[0] === 'status' && /🧪/.test(m[1])), 'message : ' + (messages.find((m) => m[0] === 'status') || [])[1]);
  const bd = collections.rouille.get(Uri.file(path.join(ROOT, 'exercises', '04_controle', 'boucles1.rs'))) || [];
  ok(bd.length >= 1, 'test en échec souligné : ' + (bd[0] && bd[0].message.split('\n')[0]));

  console.log('▶ Commandes diverses');
  messages.length = 0;
  await commands['rouille.explain']('E0382');
  await commands['rouille.stats']();
  ok(!messages.some((m) => m[0] === 'error'), 'explain/stats sans erreur ' + JSON.stringify(messages.filter((m) => m[0] === 'error')));

  ext.deactivate();
  console.log(failures ? '\n❌ ' + failures + ' échec(s)' : '\n🎉 extension OK');
  process.exit(failures ? 1 : 0);
})().catch((e) => { console.error(e); process.exit(2); });
