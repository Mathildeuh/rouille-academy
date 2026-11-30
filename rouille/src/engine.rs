//! Opérations de haut niveau, partagées par la CLI, le serveur du site et l'extension VS Code.
//! Tout renvoie du JSON pour être facilement consommé par les trois interfaces.

use crate::check::{self, Spec, Status};
use crate::course::{Course, Exercise, Kind};
use crate::json::Json;
use crate::progress::{self, Progress};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

pub fn spec_for(c: &Course, ex: &Exercise) -> Spec {
    let (bin, tests) = match ex.kind {
        Kind::File => (Some(ex.id.clone()), vec![]),
        Kind::Step => (None, ex.tests.clone()),
    };
    Spec {
        cwd: c.root.clone(),
        root: c.root.clone(),
        manifest: None,
        package: Some(ex.package.clone()),
        bin,
        tests,
        target_dir: None,
        clippy: true,
    }
}

fn badge_ids(c: &Course, p: &Progress) -> Vec<&'static str> {
    progress::badges(c, p)
        .into_iter()
        .filter(|(_, ok)| *ok)
        .map(|(id, _)| id)
        .collect()
}

/// Calcule l'XP gagnée / montée de niveau / nouveaux badges entre deux états.
fn rewards(c: &Course, before: &Progress, after: &Progress) -> Json {
    let b = badge_ids(c, before);
    let new: Vec<Json> = badge_ids(c, after)
        .into_iter()
        .filter(|id| !b.contains(id))
        .map(|id| {
            Json::obj()
                .with("id", id)
                .with("name", c.t(&format!("badge.{id}.name")))
                .with("desc", c.t(&format!("badge.{id}.desc")))
        })
        .collect();
    let lb = progress::level_of(before.total_xp());
    let la = progress::level_of(after.total_xp());
    Json::obj()
        .with("level_up", la > lb)
        .with("new_badges", new)
        .with("stats", progress::stats(c, after))
}

pub fn check_exercise(c: &Course, ex: &Exercise) -> Json {
    let outcome = check::run(&spec_for(c, ex));
    let mut j = outcome
        .to_json(&c.errors)
        .with("id", ex.id.as_str())
        .with("file", ex.file.as_str());
    let before = Progress::load(c);
    let mut after = Progress::load(c);
    let mut gained = 0;
    if outcome.status == Status::Success {
        if !after.is_done(&ex.id) {
            gained = progress::xp_for(ex.difficulty, &after, &ex.id);
            after.mark_done(&ex.id, gained);
        }
        after.add_day();
        after.save();
    }
    j.set("xp_gained", gained);
    j.set("next", progress::next_exercise(c, &after));
    if let Json::Obj(m) = rewards(c, &before, &after) {
        for (k, v) in m {
            j.set(&k, v);
        }
    }
    j
}

pub fn hint(c: &Course, ex: &Exercise) -> Json {
    let mut p = Progress::load(c);
    if !p.is_done(&ex.id) {
        p.mark_hint(&ex.id);
        p.save();
    }
    Json::obj()
        .with("id", ex.id.as_str())
        .with("hint", ex.hint.as_str())
}

pub fn solution(c: &Course, ex: &Exercise) -> Json {
    let mut p = Progress::load(c);
    if !p.is_done(&ex.id) {
        p.mark_solution(&ex.id);
        p.save();
    }
    let rel = c.solution_rel(ex);
    let code = std::fs::read_to_string(c.abs(&rel)).unwrap_or_default();
    Json::obj()
        .with("id", ex.id.as_str())
        .with("file", rel.as_str())
        .with("abs_file", c.abs(&rel).to_string_lossy().replace('\\', "/"))
        .with("code", code)
}

pub fn quiz(c: &Course, chapter: &str, score: u64, total: u64) -> Json {
    let before = Progress::load(c);
    let mut after = Progress::load(c);
    let gained = after.record_quiz(chapter, score, total);
    after.save();
    rewards(c, &before, &after).with("xp_gained", gained)
}

/// Restaure le fichier d'origine d'un exercice grâce à git.
pub fn reset(c: &Course, ex: &Exercise) -> Result<(), String> {
    let st = Command::new("git")
        .args(["checkout", "--", &ex.file])
        .current_dir(&c.root)
        .output()
        .map_err(|e| e.to_string())?;
    if st.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&st.stderr).into_owned())
    }
}

// ---------------------------------------------------------------- défis chronométrés

pub fn arena_dir(c: &Course) -> PathBuf {
    c.root.join(".rouille").join("arena")
}

pub fn arena_file(c: &Course) -> PathBuf {
    arena_dir(c).join("defi.rs")
}

fn ensure_crate(dir: &PathBuf, name: &str, bin_path: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[[bin]]\nname = \"{name}\"\npath = \"{bin_path}\"\n\n# Crate autonome, hors du workspace principal.\n[workspace]\n"
    );
    std::fs::write(dir.join("Cargo.toml"), manifest)
}

pub fn defi_start(c: &Course, id: &str) -> Result<Json, String> {
    let d = c
        .defi(id)
        .ok_or_else(|| c.tf("err.unknown_defi", &[("id", id.to_string())]))?;
    let template = std::fs::read_to_string(c.dir.join(&d.file)).map_err(|e| e.to_string())?;
    let dir = arena_dir(c);
    ensure_crate(&dir, "defi", "defi.rs").map_err(|e| e.to_string())?;
    std::fs::write(arena_file(c), &template).map_err(|e| e.to_string())?;
    let mut p = Progress::load(c);
    let start = progress::now_secs();
    p.data.set(
        "defi_active",
        Json::obj().with("id", id).with("start", start),
    );
    p.save();
    Ok(Json::obj()
        .with("id", id)
        .with("title", d.title.as_str())
        .with("time", d.time)
        .with("start", start)
        .with("code", template)
        .with("file", arena_file(c).to_string_lossy().replace('\\', "/")))
}

pub fn defi_abandon(c: &Course) {
    let mut p = Progress::load(c);
    p.data.remove("defi_active");
    p.save();
}

/// Vérifie le défi en cours (en écrivant d'abord `code` dans l'arène si fourni).
pub fn defi_check(c: &Course, code: Option<&str>) -> Result<Json, String> {
    let p0 = Progress::load(c);
    let active = p0.data["defi_active"].clone();
    let id = active["id"]
        .str()
        .ok_or_else(|| c.t("err.no_defi"))?
        .to_string();
    let d = c
        .defi(&id)
        .ok_or_else(|| c.tf("err.unknown_defi", &[("id", id.clone())]))?
        .clone();
    if let Some(code) = code {
        std::fs::write(arena_file(c), code).map_err(|e| e.to_string())?;
    }
    let dir = arena_dir(c);
    let spec = Spec {
        cwd: dir.clone(),
        root: c.root.clone(),
        manifest: Some(dir.join("Cargo.toml")),
        package: None,
        bin: Some("defi".into()),
        tests: vec![],
        target_dir: Some(c.root.join("target").join("arena")),
        clippy: false,
    };
    let outcome = check::run(&spec);
    let elapsed = progress::now_secs().saturating_sub(active["start"].u64_or(0));
    let mut j = outcome
        .to_json(&c.errors)
        .with("id", id.as_str())
        .with("elapsed", elapsed)
        .with("time", d.time);
    let before = Progress::load(c);
    let mut after = Progress::load(c);
    let mut gained = 0;
    if outcome.status == Status::Success {
        let rec = after.data["defis"][id.as_str()].clone();
        let old_best = rec["best"].u64_or(u64::MAX);
        let old_xp = rec["xp"].u64_or(0);
        let xp = if elapsed <= d.time {
            d.difficulty as u64 * 15
        } else {
            d.difficulty as u64 * 5
        };
        gained = xp.saturating_sub(old_xp);
        let new_rec = Json::obj()
            .with("best", old_best.min(elapsed))
            .with("xp", old_xp.max(xp))
            .with("count", rec["count"].u64_or(0) + 1);
        after.data.entry_obj("defis").set(&id, new_rec);
        after.data.remove("defi_active");
        after.add_day();
        after.save();
        j.set("record", elapsed < old_best);
        j.set("in_time", elapsed <= d.time);
    }
    j.set("xp_gained", gained);
    if let Json::Obj(m) = rewards(c, &before, &after) {
        for (k, v) in m {
            j.set(&k, v);
        }
    }
    Ok(j)
}

// ---------------------------------------------------------------- playground local

/// Compile et exécute un bout de code Rust (mode "run" ou "test").
pub fn playground(c: &Course, code: &str, test_mode: bool) -> Json {
    let dir = c.root.join(".rouille").join("playground");
    if let Err(e) = ensure_crate(&dir, "playground", "main.rs")
        .and_then(|_| std::fs::write(dir.join("main.rs"), code))
    {
        return Json::obj()
            .with("status", "error")
            .with("output", e.to_string());
    }
    let target = c.root.join("target").join("playground");
    let mut cmd = Command::new("cargo");
    cmd.args(["build", "--quiet", "--message-format=json"])
        .current_dir(&dir)
        .env("CARGO_TARGET_DIR", &target)
        .env("CARGO_TERM_COLOR", "never");
    if test_mode {
        cmd.args(["--tests"]);
    }
    let (ok, stdout, stderr, _) = check::run_with_timeout(cmd, Duration::from_secs(300));
    let mut diags = vec![];
    let mut exe = None;
    for line in stdout.lines().filter(|l| l.starts_with('{')) {
        let Ok(m) = Json::parse(line) else { continue };
        match m["reason"].str() {
            Some("compiler-message") => {
                let msg = &m["message"];
                let rendered = msg["rendered"].str_or("").to_string();
                let code = msg["code"]["code"].str().map(String::from);
                let lvl = msg["level"].str_or("");
                if lvl == "error" || lvl == "warning" {
                    diags.push(
                        Json::obj()
                            .with("severity", lvl)
                            .with("code", code.clone())
                            .with("message", msg["message"].str_or(""))
                            .with(
                                "line",
                                msg["spans"]
                                    .arr()
                                    .first()
                                    .map(|s| s["line_start"].u64_or(1))
                                    .unwrap_or(1),
                            )
                            .with("rendered", rendered)
                            .with("explanation", code.map(|k| c.errors[k.as_str()].clone())),
                    );
                }
            }
            Some("compiler-artifact") => {
                if let Some(e) = m["executable"].str() {
                    exe = Some(e.to_string());
                }
            }
            _ => {}
        }
    }
    let base = Json::obj().with("diagnostics", diags);
    if !ok {
        let out = if stderr.trim().is_empty() {
            String::new()
        } else {
            stderr
        };
        return base.with("status", "compile_error").with("output", out);
    }
    let Some(exe) = exe else {
        return base
            .with("status", "error")
            .with("output", "exécutable introuvable");
    };
    let mut run = Command::new(exe);
    run.current_dir(&dir).env("RUST_BACKTRACE", "0");
    if test_mode {
        run.args(["--color", "never"]);
    }
    let (ok, out, err, timed_out) = check::run_with_timeout(run, Duration::from_secs(10));
    let status = if timed_out {
        "timeout"
    } else if ok {
        "success"
    } else {
        "runtime_error"
    };
    base.with("status", status)
        .with("output", format!("{out}{err}"))
}
