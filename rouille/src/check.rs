//! Compilation + tests d'un exercice via cargo, avec diagnostics structurés.

use crate::json::Json;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Ce qu'il faut compiler et tester.
pub struct Spec {
    /// Dossier où lancer cargo.
    pub cwd: PathBuf,
    /// Racine du repo (pour rendre les chemins relatifs).
    pub root: PathBuf,
    pub manifest: Option<PathBuf>,
    pub package: Option<String>,
    pub bin: Option<String>,
    pub tests: Vec<String>,
    pub target_dir: Option<PathBuf>,
    pub clippy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    CompileError,
    TestFailed,
    Timeout,
    Success,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::CompileError => "compile_error",
            Status::TestFailed => "test_failed",
            Status::Timeout => "timeout",
            Status::Success => "success",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Suggestion {
    pub message: String,
    pub file: String,
    pub line: u64,
    pub col: u64,
    pub end_line: u64,
    pub end_col: u64,
    pub replacement: String,
}

#[derive(Clone, Debug)]
pub struct Diag {
    pub file: String,
    pub abs_file: String,
    pub line: u64,
    pub col: u64,
    pub end_line: u64,
    pub end_col: u64,
    pub severity: String,
    pub code: Option<String>,
    pub message: String,
    pub label: Option<String>,
    pub notes: Vec<String>,
    pub suggestions: Vec<Suggestion>,
    pub rendered: String,
}

pub struct Outcome {
    pub status: Status,
    pub diags: Vec<Diag>,
    pub advice: Vec<Diag>,
    pub test_output: String,
    pub failed_tests: Vec<(String, String)>,
}

fn cargo_base(spec: &Spec, sub: &str) -> Command {
    let mut cmd = Command::new("cargo");
    cmd.arg(sub);
    if let Some(m) = &spec.manifest {
        cmd.arg("--manifest-path").arg(m);
    }
    if let Some(p) = &spec.package {
        cmd.args(["-p", p]);
    }
    if let Some(b) = &spec.bin {
        cmd.args(["--bin", b]);
    }
    for t in &spec.tests {
        cmd.args(["--test", t]);
    }
    if let Some(t) = &spec.target_dir {
        cmd.env("CARGO_TARGET_DIR", t);
    }
    cmd.current_dir(&spec.cwd)
        .env("CARGO_TERM_COLOR", "never")
        .env("RUST_BACKTRACE", "0")
        .stdin(Stdio::null());
    cmd
}

/// Lance une commande avec délai max. Retourne (succès, stdout, stderr, délai dépassé).
pub fn run_with_timeout(mut cmd: Command, timeout: Duration) -> (bool, String, String, bool) {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return (
                false,
                String::new(),
                format!("Impossible de lancer cargo : {e}"),
                false,
            );
        }
    };
    let mut so = child.stdout.take().unwrap();
    let mut se = child.stderr.take().unwrap();
    let t_out = std::thread::spawn(move || {
        let mut v = Vec::new();
        let _ = so.read_to_end(&mut v);
        v
    });
    let t_err = std::thread::spawn(move || {
        let mut v = Vec::new();
        let _ = se.read_to_end(&mut v);
        v
    });
    let start = Instant::now();
    let mut timed_out = false;
    let ok = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st.success(),
            Ok(None) if start.elapsed() > timeout => {
                timed_out = true;
                kill_tree(&mut child);
                break false;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(30)),
            Err(_) => break false,
        }
    };
    let out = String::from_utf8_lossy(&t_out.join().unwrap_or_default()).into_owned();
    let err = String::from_utf8_lossy(&t_err.join().unwrap_or_default()).into_owned();
    (ok, out, err, timed_out)
}

fn kill_tree(child: &mut std::process::Child) {
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/F", "/T", "/PID", &child.id().to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn rel_path(root: &Path, cwd: &Path, file: &str) -> (String, String) {
    let p = Path::new(file);
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        cwd.join(p)
    };
    let rel = abs
        .strip_prefix(root)
        .map(|r| r.to_path_buf())
        .unwrap_or_else(|_| abs.clone());
    (
        rel.to_string_lossy().replace('\\', "/"),
        abs.to_string_lossy().replace('\\', "/"),
    )
}

fn diag_from_rustc(m: &Json, spec: &Spec) -> Option<Diag> {
    let level = m["level"].str()?;
    let severity = match level {
        "error" | "error: internal compiler error" => "error",
        "warning" => "warning",
        _ => return None,
    };
    let spans = m["spans"].arr();
    let primary = spans
        .iter()
        .find(|s| s["is_primary"].bool_or(false))
        .or(spans.first())?;
    let (file, abs_file) = rel_path(&spec.root, &spec.cwd, primary["file_name"].str_or(""));
    let mut suggestions = vec![];
    let mut notes = vec![];
    let collect_sugg = |msg: &str, spans: &[Json], out: &mut Vec<Suggestion>| {
        for s in spans {
            if let Some(rep) = s["suggested_replacement"].str() {
                let (f, _) = rel_path(&spec.root, &spec.cwd, s["file_name"].str_or(""));
                out.push(Suggestion {
                    message: msg.to_string(),
                    file: f,
                    line: s["line_start"].u64_or(1),
                    col: s["column_start"].u64_or(1),
                    end_line: s["line_end"].u64_or(1),
                    end_col: s["column_end"].u64_or(1),
                    replacement: rep.to_string(),
                });
            }
        }
    };
    collect_sugg(m["message"].str_or(""), spans, &mut suggestions);
    for ch in m["children"].arr() {
        let msg = ch["message"].str_or("");
        notes.push(format!("{}: {}", ch["level"].str_or("note"), msg));
        collect_sugg(msg, ch["spans"].arr(), &mut suggestions);
    }
    Some(Diag {
        file,
        abs_file,
        line: primary["line_start"].u64_or(1),
        col: primary["column_start"].u64_or(1),
        end_line: primary["line_end"].u64_or(1),
        end_col: primary["column_end"].u64_or(1),
        severity: severity.to_string(),
        code: m["code"]["code"].str().map(String::from),
        message: m["message"].str_or("").to_string(),
        label: primary["label"].str().map(String::from),
        notes,
        suggestions,
        rendered: m["rendered"].str_or("").to_string(),
    })
}

/// Parse la sortie `--message-format=json` de cargo.
fn parse_messages(stdout: &str, spec: &Spec) -> (Vec<Diag>, bool) {
    let mut diags: Vec<Diag> = vec![];
    let mut finished_ok = false;
    for line in stdout.lines() {
        if !line.starts_with('{') {
            continue;
        }
        let Ok(m) = Json::parse(line) else { continue };
        match m["reason"].str() {
            Some("compiler-message") => {
                if let Some(d) = diag_from_rustc(&m["message"], spec) {
                    let dup = diags
                        .iter()
                        .any(|x| x.line == d.line && x.col == d.col && x.message == d.message);
                    if !dup {
                        diags.push(d);
                    }
                }
            }
            Some("build-finished") => finished_ok = m["success"].bool_or(false),
            _ => {}
        }
    }
    (diags, finished_ok)
}

/// Extrait les tests en échec et leur message de panique.
fn parse_failures(out: &str, spec: &Spec) -> (Vec<(String, String)>, Vec<Diag>) {
    let mut fails = vec![];
    let mut diags = vec![];
    let lines: Vec<&str> = out.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        if let Some(name) = l
            .strip_prefix("---- ")
            .and_then(|r| r.strip_suffix(" stdout ----"))
        {
            let mut msg = vec![];
            let mut loc: Option<(String, u64, u64)> = None;
            i += 1;
            while i < lines.len()
                && !lines[i].starts_with("---- ")
                && !lines[i].starts_with("failures:")
            {
                let t = lines[i];
                if let Some(rest) = t.split("panicked at ").nth(1) {
                    // "chemin/fichier.rs:12:5:"
                    let rest = rest.trim_end_matches(':');
                    let parts: Vec<&str> = rest.rsplitn(3, ':').collect();
                    if parts.len() == 3 {
                        if let (Ok(c), Ok(ln)) = (parts[0].parse(), parts[1].parse()) {
                            loc = Some((parts[2].to_string(), ln, c));
                        }
                    }
                } else if !t.trim().is_empty() && !t.starts_with("note: run with") {
                    msg.push(t.to_string());
                }
                i += 1;
            }
            let msg = msg.join("\n");
            if let Some((f, ln, c)) = loc {
                let (file, abs_file) = rel_path(&spec.root, &spec.cwd, &f);
                diags.push(Diag {
                    file,
                    abs_file,
                    line: ln,
                    col: c,
                    end_line: ln,
                    end_col: c + 1,
                    severity: "error".into(),
                    code: Some("test".into()),
                    message: format!("{name} : {msg}"),
                    label: None,
                    notes: vec![],
                    suggestions: vec![],
                    rendered: String::new(),
                });
            }
            fails.push((name.to_string(), msg));
            continue;
        }
        i += 1;
    }
    (fails, diags)
}

pub fn run(spec: &Spec) -> Outcome {
    // 1. Compilation (avec diagnostics JSON).
    let mut cmd = cargo_base(spec, "test");
    cmd.args(["--no-run", "--message-format=json", "--quiet"]);
    let (ok, stdout, stderr, _) = run_with_timeout(cmd, Duration::from_secs(600));
    let (diags, finished) = parse_messages(&stdout, spec);
    if !ok || !finished {
        let mut test_output = String::new();
        if diags.iter().all(|d| d.severity != "error") {
            test_output = stderr; // erreur cargo (manifest, etc.)
        }
        return Outcome {
            status: Status::CompileError,
            diags,
            advice: vec![],
            test_output,
            failed_tests: vec![],
        };
    }

    // 2. Exécution des tests.
    let mut cmd = cargo_base(spec, "test");
    cmd.args(["--quiet", "--", "--color", "never"]);
    let (ok, out, err, timed_out) = run_with_timeout(cmd, Duration::from_secs(30));
    let test_output = format!("{out}{err}");
    if timed_out {
        return Outcome {
            status: Status::Timeout,
            diags,
            advice: vec![],
            test_output,
            failed_tests: vec![],
        };
    }
    if !ok {
        let (failed_tests, mut fdiags) = parse_failures(&test_output, spec);
        let mut all = diags;
        all.append(&mut fdiags);
        return Outcome {
            status: Status::TestFailed,
            diags: all,
            advice: vec![],
            test_output,
            failed_tests,
        };
    }

    // 3. Conseils clippy (non bloquants, ignorés si clippy est absent).
    let mut advice = vec![];
    if spec.clippy && spec.tests.is_empty() {
        let mut cmd = cargo_base(spec, "clippy");
        cmd.args(["--message-format=json", "--quiet"]);
        let (_, cout, _, _) = run_with_timeout(cmd, Duration::from_secs(120));
        let (cd, _) = parse_messages(&cout, spec);
        advice = cd
            .into_iter()
            .filter(|d| d.code.as_deref().is_some_and(|c| c.starts_with("clippy::")))
            .collect();
    }
    Outcome {
        status: Status::Success,
        diags,
        advice,
        test_output,
        failed_tests: vec![],
    }
}

impl Diag {
    pub fn to_json(&self, errors: &Json) -> Json {
        let explanation = self
            .code
            .as_deref()
            .map(|c| &errors[c])
            .filter(|e| !e.is_null())
            .cloned();
        let sugg: Vec<Json> = self
            .suggestions
            .iter()
            .map(|s| {
                Json::obj()
                    .with("message", s.message.as_str())
                    .with("file", s.file.as_str())
                    .with("line", s.line)
                    .with("col", s.col)
                    .with("end_line", s.end_line)
                    .with("end_col", s.end_col)
                    .with("replacement", s.replacement.as_str())
            })
            .collect();
        Json::obj()
            .with("file", self.file.as_str())
            .with("abs_file", self.abs_file.as_str())
            .with("line", self.line)
            .with("col", self.col)
            .with("end_line", self.end_line)
            .with("end_col", self.end_col)
            .with("severity", self.severity.as_str())
            .with("code", self.code.clone())
            .with("message", self.message.as_str())
            .with("label", self.label.clone())
            .with("notes", self.notes.clone())
            .with("suggestions", sugg)
            .with("rendered", self.rendered.as_str())
            .with("explanation", explanation)
    }
}

impl Outcome {
    pub fn to_json(&self, errors: &Json) -> Json {
        Json::obj()
            .with("status", self.status.as_str())
            .with(
                "diagnostics",
                self.diags
                    .iter()
                    .map(|d| d.to_json(errors))
                    .collect::<Vec<_>>(),
            )
            .with(
                "advice",
                self.advice
                    .iter()
                    .map(|d| d.to_json(errors))
                    .collect::<Vec<_>>(),
            )
            .with("tests_output", self.test_output.as_str())
            .with(
                "failed_tests",
                self.failed_tests
                    .iter()
                    .map(|(n, m)| {
                        Json::obj()
                            .with("name", n.as_str())
                            .with("message", m.as_str())
                    })
                    .collect::<Vec<_>>(),
            )
    }
}
