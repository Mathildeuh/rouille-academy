//! Rouille Academy — la CLI.
//!
//! Utilisation : `cargo rouille <commande>` (alias défini dans .cargo/config.toml).
//! Ajoute `--json` pour une sortie machine (utilisée par l'extension VS Code).

mod check;
mod course;
mod engine;
mod json;
mod progress;
mod server;
mod ui;
mod vsix;

use course::Course;
use json::Json;
use progress::Progress;
use std::io::{BufRead, Write};
use std::process::exit;
use std::sync::mpsc;
use std::time::{Duration, SystemTime};
use ui::*;

struct Args {
    pos: Vec<String>,
    json: bool,
    flags: Vec<String>,
    port: u16,
}

fn parse_args() -> Args {
    let mut a = Args {
        pos: vec![],
        json: false,
        flags: vec![],
        port: 4242,
    };
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < raw.len() {
        let s = &raw[i];
        if s == "--json" {
            a.json = true;
        } else if s == "--port" {
            i += 1;
            a.port = raw.get(i).and_then(|p| p.parse().ok()).unwrap_or(4242);
        } else if let Some(f) = s.strip_prefix("--") {
            a.flags.push(f.to_string());
        } else {
            a.pos.push(s.clone());
        }
        i += 1;
    }
    a
}

fn main() {
    ui::init_terminal();
    let args = parse_args();
    let c = match Course::load() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            exit(2);
        }
    };
    let cmd = args.pos.first().map(String::as_str).unwrap_or("help");
    let arg = args.pos.get(1).map(String::as_str);
    let code = match cmd {
        "list" | "liste" => cmd_list(&c, args.json),
        "check" | "verifier" | "vérifier" => cmd_check(&c, arg, args.json),
        "watch" | "suivre" => cmd_watch(&c),
        "next" | "suivant" => cmd_next(&c, args.json),
        "hint" | "indice" => cmd_hint(&c, arg, args.json),
        "solution" => cmd_solution(&c, arg, args.json),
        "stats" | "profil" => cmd_stats(&c, args.json),
        "quiz" => cmd_quiz(&c, arg),
        "defi" | "défi" => cmd_defi(&c, &args),
        "reset" => cmd_reset(&c, arg),
        "explain" | "expliquer" => cmd_explain(&c, arg, args.json),
        "site" => match server::serve(args.port, !args.flags.iter().any(|f| f == "no-open")) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("{e}");
                1
            }
        },
        "vscode" => cmd_vscode(&c, args.flags.iter().any(|f| f == "no-install")),
        "lang" | "langue" => cmd_lang(&c, arg),
        "sync" => cmd_sync(&c),
        "selftest" => cmd_selftest(&c, args.flags.iter().any(|f| f == "quick")),
        "help" | "aide" | "-h" => {
            println!("{}", c.t("help"));
            0
        }
        other => {
            eprintln!("{}", c.tf("err.unknown_cmd", &[("cmd", other.to_string())]));
            println!("{}", c.t("help"));
            1
        }
    };
    exit(code);
}

/// Exercice demandé, ou le prochain non terminé.
fn pick<'a>(c: &'a Course, arg: Option<&str>) -> Result<&'a course::Exercise, String> {
    match arg {
        Some(id) => c
            .ex(id)
            .ok_or_else(|| c.tf("err.unknown_ex", &[("id", id.to_string())])),
        None => {
            let p = Progress::load(c);
            let id = progress::next_exercise(c, &p).ok_or_else(|| c.t("all_done"))?;
            Ok(c.ex(&id).unwrap())
        }
    }
}

fn fail(e: String, json: bool) -> i32 {
    if json {
        println!("{}", Json::obj().with("error", e).dump());
    } else {
        eprintln!("{}", paint(&e, RED));
    }
    1
}

// ------------------------------------------------------------------- list / stats

fn cmd_list(c: &Course, json: bool) -> i32 {
    let p = Progress::load(c);
    if json {
        let j = Json::obj()
            .with("course", c.raw.clone())
            .with("stats", progress::stats(c, &p));
        println!("{}", j.dump());
        return 0;
    }
    let next = progress::next_exercise(c, &p);
    for ch in &c.chapters {
        let done = ch.exercises.iter().filter(|e| p.is_done(e)).count();
        println!(
            "\n{} {}  {}",
            ch.emoji,
            paint(&ch.title, BOLD),
            paint(
                &format!(
                    "{} {done}/{}",
                    bar(done as u64, ch.exercises.len() as u64, 10),
                    ch.exercises.len()
                ),
                DIM
            )
        );
        for id in &ch.exercises {
            let ex = c.ex(id).unwrap();
            let (icon, col) = if p.is_done(id) {
                ("✅", GREEN)
            } else if next.as_deref() == Some(id) {
                ("👉", YELLOW)
            } else {
                ("⬜", DIM)
            };
            println!(
                "   {icon} {:<22} {} {}",
                paint(id, col),
                stars(ex.difficulty),
                paint(&ex.title, DIM)
            );
        }
    }
    println!();
    0
}

fn cmd_stats(c: &Course, json: bool) -> i32 {
    let p = Progress::load(c);
    let s = progress::stats(c, &p);
    if json {
        println!("{}", s.dump());
        return 0;
    }
    print_stats(c, &s);
    0
}

fn print_stats(c: &Course, s: &Json) {
    let xp = s["xp"].u64_or(0);
    let lo = s["level_xp"].u64_or(0);
    println!(
        "\n🦀 {}",
        paint(
            &format!(
                "{} {} — {}",
                c.t("level"),
                s["level"].u64_or(0),
                s["level_title"].str_or("")
            ),
            BOLD
        )
    );
    match s["next_xp"].num() {
        Some(hi) => println!(
            "   {} {xp} / {} XP",
            bar(xp - lo, hi as u64 - lo, 24),
            hi as u64
        ),
        None => println!("   {} {xp} XP", bar(1, 1, 24)),
    }
    println!(
        "   ✅ {}   🔥 {}",
        c.tf(
            "stats.done",
            &[
                ("done", s["done"].u64_or(0).to_string()),
                ("total", s["total"].u64_or(0).to_string())
            ]
        ),
        c.tf("stats.streak", &[("n", s["streak"].u64_or(0).to_string())])
    );
    println!("\n   {}", paint(&c.t("badges"), BOLD));
    for b in s["badges"].arr() {
        let ok = b["unlocked"].bool_or(false);
        let line = format!("{} — {}", b["name"].str_or(""), b["desc"].str_or(""));
        println!(
            "   {} {}",
            if ok { "🏅" } else { "🔒" },
            if ok { line } else { paint(&line, DIM) }
        );
    }
    println!();
}

// ------------------------------------------------------------------- check / watch

fn cmd_check(c: &Course, arg: Option<&str>, json: bool) -> i32 {
    let ex = match pick(c, arg) {
        Ok(e) => e,
        Err(e) => return fail(e, json),
    };
    if !json {
        println!(
            "{}",
            paint(&c.tf("checking", &[("id", ex.id.clone())]), DIM)
        );
    }
    let r = engine::check_exercise(c, ex);
    if json {
        println!("{}", r.dump());
    } else {
        print_check(c, &r);
    }
    if r["status"].str() == Some("success") {
        0
    } else {
        1
    }
}

fn print_explanation(c: &Course, code: &str, e: &Json) {
    if e.is_null() {
        return;
    }
    println!(
        "  {} {}",
        paint("╭─ 🦀", YELLOW),
        paint(
            &format!(
                "{} [{code}] {}",
                c.t("ferris_explains"),
                e["title"].str_or("")
            ),
            BOLD
        )
    );
    for l in wrap(e["explain"].str_or(""), 76) {
        println!("  {} {l}", paint("│", YELLOW));
    }
    if let Some(fix) = e["fix"].str() {
        for (i, l) in wrap(fix, 74).into_iter().enumerate() {
            println!(
                "  {} {} {l}",
                paint("│", YELLOW),
                if i == 0 { "👉" } else { "  " }
            );
        }
    }
    println!(
        "  {}",
        paint(
            &format!("╰─ {}", c.tf("more_info", &[("code", code.to_string())])),
            YELLOW
        )
    );
}

fn print_check(c: &Course, r: &Json) {
    let id = r["id"].str_or("").to_string();
    let errors: Vec<&Json> = r["diagnostics"]
        .arr()
        .iter()
        .filter(|d| d["severity"].str() == Some("error"))
        .collect();
    match r["status"].str_or("") {
        "compile_error" => {
            println!(
                "\n{}",
                paint(&c.tf("res.compile_error", &[("id", id.clone())]), RED)
            );
            for d in r["diagnostics"].arr() {
                if d["code"].str() == Some("test") {
                    continue;
                }
                println!("{}", d["rendered"].str_or("").trim_end());
                if let Some(code) = d["code"].str() {
                    print_explanation(c, code, &d["explanation"]);
                }
                println!();
            }
            if errors.is_empty() {
                println!("{}", r["tests_output"].str_or(""));
            }
            println!("{}", paint(&c.t("tip.hint"), DIM));
        }
        "test_failed" => {
            println!(
                "\n{}",
                paint(&c.tf("res.test_failed", &[("id", id.clone())]), YELLOW)
            );
            for f in r["failed_tests"].arr() {
                println!("  ❌ {}", paint(f["name"].str_or(""), BOLD));
                for l in f["message"].str_or("").lines() {
                    println!("     {l}");
                }
            }
            if r["failed_tests"].arr().is_empty() {
                println!("{}", r["tests_output"].str_or(""));
            }
            println!("\n{}", paint(&c.t("tip.hint"), DIM));
        }
        "timeout" => println!("\n{}", paint(&c.t("res.timeout"), RED)),
        "success" => {
            println!(
                "\n{}",
                paint(&c.tf("res.success", &[("id", id.clone())]), GREEN)
            );
            let xp = r["xp_gained"].u64_or(0);
            if xp > 0 {
                println!("   {}", paint(&format!("+{xp} XP ✨"), YELLOW));
            }
            print_rewards(c, r);
            for a in r["advice"].arr() {
                println!("\n{}", paint(&c.t("advice"), BOLD));
                println!("{}", a["rendered"].str_or("").trim_end());
                if let Some(code) = a["code"].str() {
                    print_explanation(c, code, &a["explanation"]);
                }
            }
            match r["next"].str() {
                Some(n) => {
                    let file = c.ex(n).map(|e| e.file.clone()).unwrap_or_default();
                    println!(
                        "\n➡️  {}",
                        c.tf("next_is", &[("id", n.to_string()), ("file", file)])
                    );
                }
                None => println!("\n{}", paint(&c.t("all_done"), GREEN)),
            }
        }
        _ => println!("{}", r.pretty()),
    }
}

fn print_rewards(c: &Course, r: &Json) {
    if r["level_up"].bool_or(false) {
        let s = &r["stats"];
        println!(
            "   {}",
            paint(
                &c.tf(
                    "level_up",
                    &[
                        ("n", s["level"].u64_or(0).to_string()),
                        ("title", s["level_title"].str_or("").to_string())
                    ]
                ),
                MAGENTA
            )
        );
    }
    for b in r["new_badges"].arr() {
        println!(
            "   🏅 {} — {}",
            paint(b["name"].str_or(""), BOLD),
            b["desc"].str_or("")
        );
    }
}

fn mtime(p: &std::path::Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

fn stdin_channel() -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if tx.send(line.trim().to_lowercase()).is_err() {
                break;
            }
        }
    });
    rx
}

fn cmd_watch(c: &Course) -> i32 {
    let rx = stdin_channel();
    loop {
        let p = Progress::load(c);
        let Some(id) = progress::next_exercise(c, &p) else {
            println!("{}", paint(&c.t("all_done"), GREEN));
            return 0;
        };
        let ex = c.ex(&id).unwrap().clone();
        let path = c.abs(&ex.file);
        let mut last = mtime(&path);
        let run = |clear: bool| {
            if clear {
                print!("\x1b[2J\x1b[H");
            }
            println!(
                "{}",
                paint(
                    &c.tf(
                        "watch.header",
                        &[("id", ex.id.clone()), ("file", ex.file.clone())]
                    ),
                    CYAN
                )
            );
            let r = engine::check_exercise(c, &ex);
            print_check(c, &r);
            println!("\n{}", paint(&c.t("watch.keys"), DIM));
            r["status"].str() == Some("success")
        };
        if run(true) {
            std::thread::sleep(Duration::from_secs(2));
            continue;
        }
        loop {
            std::thread::sleep(Duration::from_millis(400));
            if let Ok(k) = rx.try_recv() {
                match k.as_str() {
                    "q" => return 0,
                    "h" | "i" => {
                        let h = engine::hint(c, &ex);
                        println!("\n💡 {}\n", h["hint"].str_or(""));
                    }
                    "l" => {
                        cmd_list(c, false);
                    }
                    _ => {
                        if run(true) {
                            break;
                        }
                    }
                }
            }
            let m = mtime(&path);
            if m != last {
                last = m;
                if run(true) {
                    std::thread::sleep(Duration::from_secs(2));
                    break;
                }
            }
        }
    }
}

fn cmd_next(c: &Course, json: bool) -> i32 {
    let p = Progress::load(c);
    let next = progress::next_exercise(c, &p);
    if json {
        let j = match next.as_deref().and_then(|id| c.ex(id)) {
            Some(e) => Json::obj()
                .with("id", e.id.as_str())
                .with("file", e.file.as_str())
                .with("chapter", e.chapter.as_str()),
            None => Json::obj().with("id", Json::Null),
        };
        println!("{}", j.dump());
        return 0;
    }
    match next.as_deref().and_then(|id| c.ex(id)) {
        Some(e) => {
            let ch = c.chapter(&e.chapter).unwrap();
            println!("{} {}", ch.emoji, paint(&ch.title, BOLD));
            println!(
                "➡️  {}",
                c.tf("next_is", &[("id", e.id.clone()), ("file", e.file.clone())])
            );
        }
        None => println!("{}", c.t("all_done")),
    }
    0
}

fn cmd_hint(c: &Course, arg: Option<&str>, json: bool) -> i32 {
    let ex = match pick(c, arg) {
        Ok(e) => e,
        Err(e) => return fail(e, json),
    };
    let h = engine::hint(c, ex);
    if json {
        println!("{}", h.dump());
    } else {
        println!("💡 {} : {}", paint(&ex.id, BOLD), h["hint"].str_or(""));
    }
    0
}

fn cmd_solution(c: &Course, arg: Option<&str>, json: bool) -> i32 {
    let ex = match pick(c, arg) {
        Ok(e) => e,
        Err(e) => return fail(e, json),
    };
    let s = engine::solution(c, ex);
    if json {
        println!("{}", s.dump());
    } else {
        println!(
            "{}",
            paint(
                &c.tf(
                    "solution.header",
                    &[("file", s["file"].str_or("").to_string())]
                ),
                YELLOW
            )
        );
        println!("{}", s["code"].str_or(""));
    }
    0
}

fn cmd_reset(c: &Course, arg: Option<&str>) -> i32 {
    let Some(ex) = arg.and_then(|id| c.ex(id)) else {
        return fail(c.t("err.reset_usage"), false);
    };
    match engine::reset(c, ex) {
        Ok(()) => {
            println!("{}", c.tf("reset.ok", &[("file", ex.file.clone())]));
            0
        }
        Err(e) => fail(e, false),
    }
}

fn cmd_explain(c: &Course, arg: Option<&str>, json: bool) -> i32 {
    let Some(code) = arg else {
        if json {
            println!("{}", c.errors.dump());
        } else {
            for k in c.errors.keys() {
                println!(
                    "{:<28} {}",
                    paint(&k, YELLOW),
                    c.errors[k.as_str()]["title"].str_or("")
                );
            }
        }
        return 0;
    };
    let mut code = code.to_uppercase();
    if code.chars().all(|ch| ch.is_ascii_digit()) {
        code = format!("E{code:0>4}");
    }
    let key = if code.starts_with("CLIPPY::") {
        code.to_lowercase()
    } else {
        code
    };
    let e = &c.errors[key.as_str()];
    if json {
        println!("{}", e.dump());
    } else if e.is_null() {
        println!("{}", c.tf("explain.unknown", &[("code", key.clone())]));
    } else {
        print_explanation(c, &key, e);
    }
    0
}

// ------------------------------------------------------------------- quiz

/// Retire l'emphase Markdown (`**gras**`, `*italique*`) pour l'affichage terminal ; garde le code entre backticks.
fn plain_md(s: &str) -> String {
    let mut out = String::new();
    let mut in_code = false;
    for ch in s.chars() {
        if ch == '`' {
            in_code = !in_code;
        }
        if ch == '*' && !in_code {
            continue;
        }
        out.push(ch);
    }
    out
}

fn cmd_quiz(c: &Course, arg: Option<&str>) -> i32 {
    let Some(ch) = arg.and_then(|id| {
        c.raw["chapters"]
            .arr()
            .iter()
            .find(|ch| ch["id"].str() == Some(id))
    }) else {
        println!("{}", c.t("quiz.usage"));
        for ch in c.chapters.iter().filter(|ch| ch.quiz_len > 0) {
            println!("  {} {:<18} {}", ch.emoji, paint(&ch.id, YELLOW), ch.title);
        }
        return 1;
    };
    let qs = ch["quiz"].arr();
    let mut score = 0;
    let stdin = std::io::stdin();
    for (i, q) in qs.iter().enumerate() {
        println!(
            "\n{} {}",
            paint(&format!("[{}/{}]", i + 1, qs.len()), DIM),
            paint(&plain_md(q["q"].str_or("")), BOLD)
        );
        if let Some(code) = q["code"].str() {
            println!("{}", paint(code, CYAN));
        }
        let n = q["choices"].arr().len() as u64;
        // Les réponses dans un ordre différent à chaque fois : on retient la bonne, pas sa place.
        let order = shuffled(q["choices"].arr().len());
        for (j, &k) in order.iter().enumerate() {
            let choice = &q["choices"].arr()[k];
            println!("   {}) {}", j + 1, plain_md(choice.str_or("")));
        }
        // Redemande tant que la réponse n'est pas un numéro valide ; fin d'entrée = on arrête sans rien enregistrer.
        let ans = loop {
            print!("> ");
            let _ = std::io::stdout().flush();
            let mut line = String::new();
            match stdin.lock().read_line(&mut line) {
                Ok(0) | Err(_) => {
                    println!();
                    return 1;
                }
                Ok(_) => {}
            }
            match line.trim().parse::<u64>() {
                Ok(k) if (1..=n).contains(&k) => break order[k as usize - 1] as u64,
                _ => println!(
                    "{}",
                    paint(&c.tf("quiz.invalid", &[("n", n.to_string())]), DIM)
                ),
            }
        };
        if ans == q["answer"].u64_or(0) {
            score += 1;
            println!("{}", paint(&c.t("quiz.right"), GREEN));
        } else {
            let good = q["choices"]
                .arr()
                .get(q["answer"].u64_or(0) as usize)
                .and_then(|x| x.str())
                .unwrap_or("");
            println!(
                "{}",
                paint(&c.tf("quiz.wrong", &[("answer", plain_md(good))]), RED)
            );
        }
        if let Some(e) = q["explain"].str() {
            println!("   {}", paint(&plain_md(e), DIM));
        }
    }
    let r = engine::quiz(c, ch["id"].str_or(""), score, qs.len() as u64);
    println!(
        "\n{}",
        paint(
            &c.tf(
                "quiz.score",
                &[
                    ("score", score.to_string()),
                    ("total", qs.len().to_string())
                ]
            ),
            BOLD
        )
    );
    let xp = r["xp_gained"].u64_or(0);
    if xp > 0 {
        println!("   {}", paint(&format!("+{xp} XP ✨"), YELLOW));
    }
    print_rewards(c, &r);
    0
}

// ------------------------------------------------------------------- défis

fn fmt_time(s: u64) -> String {
    format!("{}:{:02}", s / 60, s % 60)
}

fn cmd_defi(c: &Course, args: &Args) -> i32 {
    let sub = args.pos.get(1).map(String::as_str).unwrap_or("list");
    let json = args.json;
    match sub {
        "list" | "liste" => {
            let p = Progress::load(c);
            if json {
                println!(
                    "{}",
                    Json::obj()
                        .with("defis", c.raw["defis"].clone())
                        .with("progress", p.data["defis"].clone())
                        .dump()
                );
                return 0;
            }
            println!("\n⏱️  {}\n", paint(&c.t("defi.title"), BOLD));
            for d in &c.defis {
                let best = p.data["defis"][d.id.as_str()]["best"].num();
                let rec = best
                    .map(|b| format!("🏆 {}", fmt_time(b as u64)))
                    .unwrap_or_default();
                println!(
                    "  {:<18} {} {:<36} ⏳ {:<6} {}",
                    paint(&d.id, YELLOW),
                    stars(d.difficulty),
                    d.title,
                    fmt_time(d.time),
                    paint(&rec, GREEN)
                );
            }
            println!("\n{}", paint(&c.t("defi.usage"), DIM));
            0
        }
        "start" | "lancer" => {
            let Some(id) = args.pos.get(2) else {
                return fail(c.t("defi.usage"), json);
            };
            let r = match engine::defi_start(c, id) {
                Ok(r) => r,
                Err(e) => return fail(e, json),
            };
            if json {
                println!("{}", r.dump());
                return 0;
            }
            let d = c.defi(id).unwrap().clone();
            println!("\n⏱️  {}", paint(&d.title, BOLD));
            println!("   {}", d.description);
            println!(
                "\n{}",
                c.tf(
                    "defi.started",
                    &[
                        ("file", r["file"].str_or("").to_string()),
                        ("time", fmt_time(d.time))
                    ]
                )
            );
            defi_watch(c, &d)
        }
        "check" | "verifier" => match engine::defi_check(c, None) {
            Ok(r) => {
                if json {
                    println!("{}", r.dump());
                } else {
                    print_defi_result(c, &r);
                }
                if r["status"].str() == Some("success") {
                    0
                } else {
                    1
                }
            }
            Err(e) => fail(e, json),
        },
        "abandon" => {
            engine::defi_abandon(c);
            if json {
                println!("{}", Json::obj().with("ok", true).dump());
            } else {
                println!("{}", c.t("defi.abandoned"));
            }
            0
        }
        _ => fail(c.t("defi.usage"), json),
    }
}

fn print_defi_result(c: &Course, r: &Json) {
    if r["status"].str() == Some("success") {
        let t = fmt_time(r["elapsed"].u64_or(0));
        let key = if r["in_time"].bool_or(false) {
            "defi.win"
        } else {
            "defi.late"
        };
        println!("\n{}", paint(&c.tf(key, &[("time", t)]), GREEN));
        if r["record"].bool_or(false) {
            println!("   {}", paint(&c.t("defi.record"), YELLOW));
        }
        let xp = r["xp_gained"].u64_or(0);
        if xp > 0 {
            println!("   {}", paint(&format!("+{xp} XP ✨"), YELLOW));
        }
        print_rewards(c, r);
    } else {
        print_check(c, r);
    }
}

fn defi_watch(c: &Course, d: &course::Defi) -> i32 {
    let rx = stdin_channel();
    let path = engine::arena_file(c);
    let mut last = mtime(&path);
    let start = std::time::Instant::now();
    println!("{}", paint(&c.t("defi.keys"), DIM));
    loop {
        std::thread::sleep(Duration::from_millis(250));
        let el = start.elapsed().as_secs();
        let remaining = d.time as i64 - el as i64;
        let txt = if remaining >= 0 {
            format!("⏳ {}   ", fmt_time(remaining as u64))
        } else {
            paint(&format!("⌛ +{}   ", fmt_time((-remaining) as u64)), RED)
        };
        print!("\r{txt}");
        let _ = std::io::stdout().flush();
        let mut force = false;
        if let Ok(k) = rx.try_recv() {
            match k.as_str() {
                "q" => {
                    engine::defi_abandon(c);
                    println!("\n{}", c.t("defi.abandoned"));
                    return 1;
                }
                _ => force = true,
            }
        }
        let m = mtime(&path);
        if m != last || force {
            last = m;
            println!("\n{}", paint(&c.t("checking_defi"), DIM));
            match engine::defi_check(c, None) {
                Ok(r) => {
                    print_defi_result(c, &r);
                    if r["status"].str() == Some("success") {
                        return 0;
                    }
                }
                Err(e) => return fail(e, false),
            }
        }
    }
}

// ------------------------------------------------------------------- vscode / lang / sync

fn cmd_vscode(c: &Course, no_install: bool) -> i32 {
    let vsix = match vsix::build(c) {
        Ok(p) => p,
        Err(e) => return fail(e, false),
    };
    println!(
        "{}",
        c.tf("vscode.built", &[("file", vsix.display().to_string())])
    );
    if no_install {
        return 0;
    }
    match vsix::install(&vsix) {
        Ok(cli) => {
            println!(
                "{}",
                paint(&c.tf("vscode.installed", &[("cli", cli)]), GREEN)
            );
            0
        }
        Err(_) => {
            println!(
                "{}",
                c.tf("vscode.manual", &[("file", vsix.display().to_string())])
            );
            1
        }
    }
}

fn cmd_lang(c: &Course, arg: Option<&str>) -> i32 {
    let avail = engine::languages(c);
    match arg {
        None => {
            println!(
                "{} : {} ({})",
                c.t("lang.current"),
                c.lang,
                avail.join(", ")
            );
            0
        }
        Some(l) if avail.iter().any(|a| a == l) => match engine::switch_lang(c, l) {
            Ok(n) => {
                // Le message vient de la nouvelle langue.
                let c2 = Course::load().ok();
                let t = |k: &str, n: usize| {
                    c2.as_ref()
                        .map(|c2| c2.tf(k, &[("n", n.to_string())]))
                        .unwrap_or_default()
                };
                println!("✅ {l}");
                if n > 0 {
                    println!("{}", t("lang.swapped", n));
                }
                0
            }
            Err(e) => fail(e, false),
        },
        Some(l) => fail(format!("{l} ? ({})", avail.join(", ")), false),
    }
}

/// Les autres langues doivent suivre le français : mêmes textes d'interface, mêmes exercices,
/// mêmes quiz, et le même code (seuls les commentaires changent).
fn check_translations(c: &Course, problems: &mut Vec<String>) {
    let course = c.root.join("course");
    let read = |p: std::path::PathBuf| {
        std::fs::read_to_string(&p)
            .ok()
            .and_then(|s| Json::parse(&s).ok())
            .unwrap_or_default()
    };
    let fr_ui = read(course.join("fr").join("ui.json"));
    let fr = read(course.join("fr").join("course.json"));
    let exs = |j: &Json| {
        j["exercises"]
            .arr()
            .iter()
            .map(|e| {
                format!(
                    "{}|{}|{}",
                    e["id"].str_or(""),
                    e["file"].str_or(""),
                    e["after"].u64_or(99)
                )
            })
            .collect::<Vec<_>>()
    };
    let quiz = |j: &Json| {
        j["quiz"]
            .arr()
            .iter()
            .map(|q| (q["choices"].arr().len(), q["answer"].u64_or(99)))
            .collect::<Vec<_>>()
    };
    let defis = |j: &Json| {
        j["defis"]
            .arr()
            .iter()
            .map(|d| {
                (
                    d["id"].str_or("").to_string(),
                    d["file"].str_or("").to_string(),
                )
            })
            .collect::<Vec<_>>()
    };
    // Leçon et exercices s'intercalent : chaque exercice vient après une partie (## ) de la leçon,
    // dans l'ordre des exercices.
    for lang in engine::languages(c) {
        let dir = course.join(&lang);
        for ch in read(dir.join("course.json"))["chapters"].arr() {
            let id = ch["id"].str_or("?");
            let parts = ch["lesson"]
                .str()
                .and_then(|l| std::fs::read_to_string(dir.join(l)).ok())
                .map(|md| md.lines().filter(|l| l.starts_with("## ")).count() as u64)
                .unwrap_or(0);
            let mut last = 0;
            for e in ch["exercises"].arr() {
                let k = e["after"].u64_or(u64::MAX);
                if k >= parts || k < last {
                    problems.push(format!(
                        "{lang}/course.json : {} doit venir après une partie de la leçon de {id} (0 à {}), dans l'ordre",
                        e["id"].str_or("?"),
                        parts.saturating_sub(1)
                    ));
                }
                last = k.min(parts);
            }
        }
    }
    for lang in engine::languages(c) {
        if lang == "fr" {
            continue;
        }
        let dir = course.join(&lang);
        let ui = read(dir.join("ui.json"));
        for k in fr_ui.keys() {
            if ui[k.as_str()].is_null() {
                problems.push(format!("{lang}/ui.json : texte manquant {k}"));
            }
        }
        let tr = read(dir.join("course.json"));
        let (a, b) = (fr["chapters"].arr(), tr["chapters"].arr());
        if a.len() != b.len() {
            problems.push(format!(
                "{lang}/course.json : {} chapitres au lieu de {}",
                b.len(),
                a.len()
            ));
        }
        for (x, y) in a.iter().zip(b) {
            let id = x["id"].str_or("?");
            if y["id"].str() != Some(id) {
                problems.push(format!(
                    "{lang}/course.json : chapitre {id} manquant ou déplacé"
                ));
                continue;
            }
            if let Some(l) = y["lesson"].str() {
                if !dir.join(l).is_file() {
                    problems.push(format!("{lang} : leçon manquante {l}"));
                }
            }
            if exs(x) != exs(y) {
                problems.push(format!(
                    "{lang}/course.json : exercices différents dans {id}"
                ));
            }
            if quiz(x) != quiz(y) {
                problems.push(format!("{lang}/course.json : quiz différent dans {id}"));
            }
        }
        if defis(&fr) != defis(&tr) {
            problems.push(format!("{lang}/course.json : défis différents"));
        }
        if bugs(&fr) != bugs(&tr) {
            problems.push(format!("{lang}/course.json : bugs du jour différents"));
        }
        for (id, file) in bugs(&tr) {
            let a = std::fs::read_to_string(course.join("fr").join(&file)).unwrap_or_default();
            match std::fs::read_to_string(dir.join(&file)) {
                Ok(_) if dir.join("solutions").is_dir() => {
                    if !dir
                        .join("solutions")
                        .join("bugs")
                        .join(format!("{id}.rs"))
                        .is_file()
                    {
                        problems.push(format!("{lang} : solution du bug du jour {id} manquante"));
                    }
                }
                Ok(b) if engine::code_only(&a) == engine::code_only(&b) => {}
                Ok(_) => problems.push(format!(
                    "{lang} : le code du bug du jour {id} diffère du français"
                )),
                Err(_) => problems.push(format!("{lang} : bug du jour manquant {file}")),
            }
        }
        // Code traduit (noms et textes) : il faut ses solutions et les tests des projets, traduits
        // eux aussi (l'étape 2 les fait passer). Sinon, seuls les commentaires changent.
        let translated = dir.join("solutions").is_dir();
        for (id, file) in defis(&tr) {
            let a = std::fs::read_to_string(course.join("fr").join(&file)).unwrap_or_default();
            let fname = std::path::Path::new(&file)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            match std::fs::read_to_string(dir.join(&file)) {
                Ok(_) if translated => {
                    if !dir.join("solutions").join("defis").join(&fname).is_file() {
                        problems.push(format!("{lang} : solution du défi {id} manquante"));
                    }
                }
                Ok(b) if engine::code_only(&a) == engine::code_only(&b) => {}
                Ok(_) => {
                    problems.push(format!("{lang} : le code du défi {id} diffère du français"))
                }
                Err(_) => problems.push(format!("{lang} : défi manquant {file}")),
            }
        }
        for e in &c.exercises {
            if translated {
                let sol = format!("solutions/{}", e.file.trim_start_matches("exercises/"));
                if !dir.join(&e.file).is_file() {
                    problems.push(format!("{lang} : exercice traduit manquant {}", e.file));
                }
                if !dir.join(&sol).is_file() {
                    problems.push(format!("{lang} : solution traduite manquante {sol}"));
                }
                for t in &e.tests {
                    let rel = format!("projets/{}/tests/{t}.rs", e.package);
                    if !dir.join(&rel).is_file() {
                        problems.push(format!("{lang} : tests traduits manquants {rel}"));
                    }
                }
                continue;
            }
            let Ok(b) = std::fs::read_to_string(dir.join(&e.file)) else {
                continue;
            };
            let a = engine::original(c, &e.file, "fr").unwrap_or_default();
            if engine::code_only(&a) != engine::code_only(&b) {
                problems.push(format!("{lang}/{} : le code diffère du français", e.file));
            }
        }
    }
}

/// Les bugs du jour d'un course.json : (id, fichier relatif à course/<langue>).
fn bugs(raw: &Json) -> Vec<(String, String)> {
    raw["bugs"]
        .arr()
        .iter()
        .map(|b| {
            (
                b["id"].str_or("").to_string(),
                b["file"].str_or("").to_string(),
            )
        })
        .collect()
}

/// Régénère les manifestes Cargo à partir de course.json.
fn manifests(c: &Course) -> Vec<(std::path::PathBuf, String)> {
    let header = "# Généré par `cargo rouille sync` à partir de course/*/course.json — ne pas modifier à la main.\n";
    let mut ex = format!(
        "{header}[package]\nname = \"exercises\"\nversion = \"0.1.0\"\nedition.workspace = true\npublish = false\nautobins = false\nautotests = false\nautoexamples = false\nautobenches = false\n\n[lints.rust]\ndead_code = \"allow\"\nunused_variables = \"allow\"\nunused_imports = \"allow\"\nunused_mut = \"allow\"\n"
    );
    let mut sol = format!(
        "{header}[package]\nname = \"solutions\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\nautobins = false\nautotests = false\nautoexamples = false\nautobenches = false\n\n[lints.rust]\ndead_code = \"allow\"\n"
    );
    let mut out = vec![];
    for e in &c.exercises {
        if e.kind == course::Kind::File {
            let rel = e.file.trim_start_matches("exercises/");
            ex.push_str(&format!(
                "\n[[bin]]\nname = \"{}\"\npath = \"{rel}\"\n",
                e.id
            ));
            sol.push_str(&format!(
                "\n[[bin]]\nname = \"{}\"\npath = \"{rel}\"\n",
                e.id
            ));
        }
    }
    for d in &c.defis {
        let fname = std::path::Path::new(&d.file)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        sol.push_str(&format!(
            "\n[[bin]]\nname = \"defi_{}\"\npath = \"defis/{fname}\"\n",
            d.id
        ));
    }
    for (id, _) in bugs(&c.raw) {
        sol.push_str(&format!(
            "\n[[bin]]\nname = \"bug_{id}\"\npath = \"bugs/{id}.rs\"\n"
        ));
    }
    sol.push_str("\n[workspace]\nmembers = [\".\", \"projets/*\"]\n");
    // Un manifeste par projet de solution, qui réutilise les tests du projet élève.
    for ch in c.chapters.iter().filter(|ch| ch.kind == "project") {
        let Some(last) = ch.exercises.last().and_then(|id| c.ex(id)) else {
            continue;
        };
        let pkg = &last.package;
        let mut m = format!(
            "{header}[package]\nname = \"{pkg}\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\nautotests = false\n\n[lib]\npath = \"src/lib.rs\"\n"
        );
        for t in &last.tests {
            m.push_str(&format!(
                "\n[[test]]\nname = \"{t}\"\npath = \"../../../projets/{pkg}/tests/{t}.rs\"\n"
            ));
        }
        for dir in solution_dirs(c) {
            out.push((dir.join("projets").join(pkg).join("Cargo.toml"), m.clone()));
        }
    }
    out.push((c.root.join("exercises").join("Cargo.toml"), ex));
    for dir in solution_dirs(c) {
        out.push((dir.join("Cargo.toml"), sol.clone()));
    }
    out
}

/// Les dossiers de solutions : `solutions/` (français) puis `course/<langue>/solutions/`
/// pour chaque langue dont le code est traduit (noms et textes).
fn solution_dirs(c: &Course) -> Vec<std::path::PathBuf> {
    let mut v = vec![c.root.join("solutions")];
    for lang in engine::languages(c) {
        let d = c.root.join("course").join(&lang).join("solutions");
        if lang != "fr" && d.is_dir() {
            v.push(d);
        }
    }
    v
}

fn cmd_sync(c: &Course) -> i32 {
    for (p, content) in manifests(c) {
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if std::fs::read_to_string(&p).ok().as_deref() != Some(content.as_str()) {
            if let Err(e) = std::fs::write(&p, content) {
                return fail(e.to_string(), false);
            }
            println!("✏️  {}", p.strip_prefix(&c.root).unwrap_or(&p).display());
        }
    }
    println!("✅ sync");
    0
}

// ------------------------------------------------------------------- selftest (mainteneurs / CI)

fn ui_keys_used(c: &Course) -> Vec<String> {
    let mut keys = vec![];
    let files = [
        "rouille/src/main.rs",
        "rouille/src/engine.rs",
        "rouille/src/server.rs",
        "rouille/src/progress.rs",
        "site/app.js",
        "vscode-extension/extension.js",
    ];
    for f in files {
        let txt = std::fs::read_to_string(c.abs(f)).unwrap_or_default();
        for pat in ["t(\"", "tf(\"", "t('", "tf('"] {
            for (i, _) in txt.match_indices(pat) {
                // ignore les identifiants qui finissent par t (ex: `print(`)
                let prev = txt[..i].chars().last().unwrap_or(' ');
                if prev.is_alphanumeric() || prev == '_' {
                    continue;
                }
                let rest = &txt[i + pat.len()..];
                let q = pat.chars().last().unwrap();
                if let Some(end) = rest.find(q) {
                    let k = &rest[..end];
                    // `t('level.' + n)` : préfixe dynamique, couvert par les familles ajoutées plus bas.
                    if !k.is_empty() && !k.contains(' ') && !k.contains('{') && !k.ends_with('.') {
                        keys.push(k.to_string());
                    }
                }
            }
        }
    }
    for i in 0..progress::LEVELS.len() {
        keys.push(format!("level.{i}"));
    }
    let p = Progress::load(c);
    for (b, _) in progress::badges(c, &p) {
        keys.push(format!("badge.{b}.name"));
        keys.push(format!("badge.{b}.desc"));
    }
    keys.sort();
    keys.dedup();
    keys
}

fn cmd_selftest(c: &Course, quick: bool) -> i32 {
    let mut problems: Vec<String> = vec![];
    let mut ids = std::collections::HashSet::new();
    // 1. Cohérence du contenu.
    for ch in c.raw["chapters"].arr() {
        let id = ch["id"].str_or("?");
        if let Some(l) = ch["lesson"].str() {
            if !c.dir.join(l).is_file() {
                problems.push(format!("leçon manquante : {l}"));
            }
        }
        for (i, q) in ch["quiz"].arr().iter().enumerate() {
            let n = q["choices"].arr().len() as u64;
            if n < 2 || q["answer"].u64_or(99) >= n {
                problems.push(format!("quiz {id}#{i} invalide"));
            }
        }
    }
    for e in &c.exercises {
        if !ids.insert(e.id.clone()) {
            problems.push(format!("id dupliqué : {}", e.id));
        }
        if !c.abs(&e.file).is_file() {
            problems.push(format!("fichier manquant : {}", e.file));
        }
        let sol = format!("solutions/{}", e.file.trim_start_matches("exercises/"));
        if !c.abs(&sol).is_file() {
            problems.push(format!("solution manquante : {sol}"));
        }
        if e.hint.is_empty() {
            problems.push(format!("indice manquant : {}", e.id));
        }
        for t in &e.tests {
            let p = c.abs(&format!("projets/{}/tests/{t}.rs", e.package));
            if !p.is_file() {
                problems.push(format!("test manquant : {}", p.display()));
            }
        }
    }
    for d in &c.defis {
        if !c.dir.join(&d.file).is_file() {
            problems.push(format!("défi manquant : {}", d.file));
        }
        let fname = std::path::Path::new(&d.file)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        if !c.abs(&format!("solutions/defis/{fname}")).is_file() {
            problems.push(format!("solution de défi manquante : {fname}"));
        }
    }
    for (id, file) in bugs(&c.raw) {
        if file != format!("bugs/{id}.rs") || !c.dir.join(&file).is_file() {
            problems.push(format!("bug du jour manquant : {file}"));
        }
        if !c.abs(&format!("solutions/bugs/{id}.rs")).is_file() {
            problems.push(format!("solution du bug du jour manquante : {id}"));
        }
    }
    for (p, content) in manifests(c) {
        if std::fs::read_to_string(&p).ok().as_deref() != Some(content.as_str()) {
            problems.push(format!(
                "{} n'est pas à jour : lance `cargo rouille sync`",
                p.display()
            ));
        }
    }
    // Le site (mode statique) recopie la table des niveaux : elle doit rester identique.
    let levels_js = format!(
        "const LEVELS = [{}];",
        progress::LEVELS
            .iter()
            .map(|l| l.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    if !std::fs::read_to_string(c.abs("site/app.js"))
        .unwrap_or_default()
        .contains(&levels_js)
    {
        problems.push(format!("site/app.js doit contenir `{levels_js}`"));
    }
    for k in ui_keys_used(c) {
        if c.ui[k.as_str()].is_null() {
            problems.push(format!("texte d'interface manquant dans ui.json : {k}"));
        }
    }
    check_translations(c, &mut problems);
    println!(
        "📋 {} {}",
        c.t("selftest.content"),
        if problems.is_empty() { "✅" } else { "❌" }
    );

    // 2. Toutes les solutions compilent et passent leurs tests.
    print!("🧪 {} ", c.t("selftest.solutions"));
    let _ = std::io::stdout().flush();
    let mut all_ok = true;
    for dir in solution_dirs(c) {
        let mut cmd = std::process::Command::new("cargo");
        cmd.args(["test", "--workspace", "--quiet", "--manifest-path"])
            .arg(dir.join("Cargo.toml"))
            .env("CARGO_TERM_COLOR", "never");
        let (ok, out, err, _) = check::run_with_timeout(cmd, Duration::from_secs(1800));
        if !ok {
            all_ok = false;
            problems.push(format!(
                "des solutions échouent ({}) :\n{out}\n{err}",
                dir.display()
            ));
        }
    }
    println!("{}", if all_ok { "✅" } else { "❌" });

    // 3. Aucun exercice ne doit déjà être résolu au départ.
    if !quick {
        println!("🔒 {}", c.t("selftest.exercises"));
        for e in &c.exercises {
            let spec = check::Spec {
                clippy: false,
                ..engine::spec_for(c, e)
            };
            let st = check::run(&spec).status;
            let ok = st != check::Status::Success;
            println!(
                "   {} {:<24} {}",
                if ok { "✅" } else { "❌" },
                e.id,
                paint(st.as_str(), DIM)
            );
            if !ok {
                problems.push(format!("l'exercice {} passe déjà sans modification", e.id));
            }
        }
        let out = std::env::temp_dir().join(format!("rouille-bug-{}", std::process::id()));
        let langs = engine::languages(c);
        let all = langs
            .iter()
            .flat_map(|l| bugs(&c.raw).into_iter().map(move |b| (l, b)));
        for (lang, (id, file)) in all {
            let mut cmd = std::process::Command::new("rustc");
            cmd.args([
                "--edition",
                "2024",
                "--test",
                "--error-format",
                "short",
                "-o",
            ])
            .arg(&out)
            .arg(c.root.join("course").join(lang).join(&file));
            let (compiles, _, _, _) = check::run_with_timeout(cmd, Duration::from_secs(120));
            println!(
                "   {} {:<24} {}",
                if compiles { "❌" } else { "✅" },
                format!("bug_{id} ({lang})"),
                paint(if compiles { "success" } else { "compile_error" }, DIM)
            );
            if compiles {
                problems.push(format!("le bug du jour {id} ({lang}) compile déjà"));
            }
        }
        let _ = std::fs::remove_file(&out);
        let _ = std::fs::remove_file(out.with_extension("exe"));
        let _ = std::fs::remove_file(out.with_extension("pdb"));
    }

    if problems.is_empty() {
        println!("\n{}", paint("🎉 selftest OK", GREEN));
        0
    } else {
        println!();
        for p in &problems {
            println!("{} {p}", paint("✗", RED));
        }
        1
    }
}

/// Les indices 0..n dans un ordre mélangé (Fisher-Yates, graine tirée de l'horloge : pas besoin de mieux pour un quiz).
fn shuffled(n: usize) -> Vec<usize> {
    let mut v: Vec<usize> = (0..n).collect();
    let mut x = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9e37_79b9_7f4a_7c15)
        | 1;
    for i in (1..n).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        v.swap(i, (x % (i as u64 + 1)) as usize);
    }
    v
}
