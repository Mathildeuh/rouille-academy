//! Petit serveur HTTP local (std uniquement) pour le site Rouille Academy.
//! Écoute uniquement sur 127.0.0.1 et refuse les requêtes venant d'autres origines.

use crate::course::Course;
use crate::engine;
use crate::json::Json;
use crate::progress::{self, Progress};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path};
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct Ctx {
    port: u16,
    /// Une seule opération cargo à la fois (compilation, tests, playground).
    cargo: Mutex<()>,
}

pub fn serve(port: u16, open: bool) -> Result<(), String> {
    let mut bound = None;
    for p in port..port + 20 {
        if let Ok(l) = TcpListener::bind(("127.0.0.1", p)) {
            bound = Some((l, p));
            break;
        }
    }
    let (listener, port) = bound.ok_or("Aucun port libre trouvé")?;
    let c = Course::load()?;
    let url = format!("http://localhost:{port}/");
    println!("{}", c.tf("site.running", &[("url", url.clone())]));
    println!("{}", c.t("site.stop"));
    if open {
        open_browser(&url);
    }
    let ctx = Arc::new(Ctx {
        port,
        cargo: Mutex::new(()),
    });
    for stream in listener.incoming().flatten() {
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = handle(stream, &ctx);
        });
    }
    Ok(())
}

pub fn open_browser(url: &str) {
    #[cfg(windows)]
    let r = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(url).spawn();
    let _ = r;
}

struct Req {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

impl Req {
    fn header(&self, k: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(h, _)| h == k)
            .map(|(_, v)| v.as_str())
    }
}

fn read_req(stream: &TcpStream) -> Option<Req> {
    let mut r = BufReader::new(stream);
    let mut line = String::new();
    r.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    let mut headers = vec![];
    loop {
        let mut h = String::new();
        if r.read_line(&mut h).ok()? == 0 {
            break;
        }
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
        if headers.len() > 100 {
            return None;
        }
    }
    let len: usize = headers
        .iter()
        .find(|(k, _)| k == "content-length")
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);
    if len > 2_000_000 {
        return None;
    }
    let mut body = vec![0; len];
    r.read_exact(&mut body).ok()?;
    Some(Req {
        method,
        path,
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

fn respond(mut s: &TcpStream, status: &str, ctype: &str, body: &[u8]) -> std::io::Result<()> {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len()
    );
    s.write_all(head.as_bytes())?;
    s.write_all(body)?;
    s.flush()
}

fn json_resp(s: &TcpStream, j: &Json) -> std::io::Result<()> {
    respond(
        s,
        "200 OK",
        "application/json; charset=utf-8",
        j.dump().as_bytes(),
    )
}

fn err_resp(s: &TcpStream, status: &str, msg: &str) -> std::io::Result<()> {
    let j = Json::obj().with("error", msg);
    respond(
        s,
        status,
        "application/json; charset=utf-8",
        j.dump().as_bytes(),
    )
}

fn content_type(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "md" | "rs" | "txt" | "toml" => "text/plain; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

/// Sert un fichier statique en empêchant toute sortie du dossier autorisé.
fn serve_file(s: &TcpStream, base: &Path, rel: &str) -> std::io::Result<()> {
    let rel = percent_decode(rel);
    let rel_path = Path::new(rel.trim_start_matches('/'));
    if rel_path
        .components()
        .any(|c| !matches!(c, Component::Normal(_)))
    {
        return err_resp(s, "403 Forbidden", "chemin interdit");
    }
    let mut p = base.join(rel_path);
    if p.is_dir() {
        p = p.join("index.html");
    }
    match std::fs::read(&p) {
        Ok(b) => respond(s, "200 OK", content_type(&p), &b),
        Err(_) => err_resp(s, "404 Not Found", "introuvable"),
    }
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) =
                u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or(""), 16)
            {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn origin_ok(req: &Req, port: u16) -> bool {
    let allowed_hosts = [format!("localhost:{port}"), format!("127.0.0.1:{port}")];
    let host_ok = req
        .header("host")
        .is_some_and(|h| allowed_hosts.iter().any(|a| a == h));
    let origin_ok = req
        .header("origin")
        .is_none_or(|o| allowed_hosts.iter().any(|a| o == format!("http://{a}")));
    host_ok && origin_ok
}

fn handle(stream: TcpStream, ctx: &Ctx) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(15)))?;
    let Some(req) = read_req(&stream) else {
        return Ok(());
    };
    if !origin_ok(&req, ctx.port) {
        return err_resp(&stream, "403 Forbidden", "origine refusée");
    }
    // Le cours est rechargé à chaque requête : on peut éditer le contenu sans relancer.
    let c = match Course::load() {
        Ok(c) => c,
        Err(e) => return err_resp(&stream, "500 Internal Server Error", &e),
    };
    let path = req.path.split('?').next().unwrap_or("/").to_string();
    let seg: Vec<&str> = path.trim_matches('/').split('/').collect();
    let body = Json::parse(&req.body).unwrap_or_default();

    match (req.method.as_str(), seg.as_slice()) {
        ("GET", ["api", "state"]) => {
            let p = Progress::load(&c);
            let j = Json::obj()
                .with("mode", "local")
                .with("lang", c.lang.as_str())
                .with("root", c.root.to_string_lossy().replace('\\', "/"))
                .with("course", c.raw.clone())
                .with("ui", c.ui.clone())
                .with("stats", progress::stats(&c, &p));
            json_resp(&stream, &j)
        }
        ("GET", ["api", "exercise", id]) => match c.ex(id) {
            Some(ex) => {
                let code = std::fs::read_to_string(c.abs(&ex.file)).unwrap_or_default();
                let abs = c.abs(&ex.file).to_string_lossy().replace('\\', "/");
                json_resp(
                    &stream,
                    &Json::obj()
                        .with("id", *id)
                        .with("code", code)
                        .with("abs_file", abs),
                )
            }
            None => err_resp(&stream, "404 Not Found", "exercice inconnu"),
        },
        ("POST", ["api", "check", id]) => match c.ex(id) {
            Some(ex) => {
                let _g = ctx.cargo.lock();
                json_resp(&stream, &engine::check_exercise(&c, ex))
            }
            None => err_resp(&stream, "404 Not Found", "exercice inconnu"),
        },
        ("POST", ["api", "hint", id]) => match c.ex(id) {
            Some(ex) => json_resp(&stream, &engine::hint(&c, ex)),
            None => err_resp(&stream, "404 Not Found", "exercice inconnu"),
        },
        ("POST", ["api", "solution", id]) => match c.ex(id) {
            Some(ex) => json_resp(&stream, &engine::solution(&c, ex)),
            None => err_resp(&stream, "404 Not Found", "exercice inconnu"),
        },
        ("POST", ["api", "quiz", ch]) => {
            let j = engine::quiz(&c, ch, body["score"].u64_or(0), body["total"].u64_or(0));
            json_resp(&stream, &j)
        }
        ("POST", ["api", "run"]) => {
            let _g = ctx.cargo.lock();
            let j = engine::playground(
                &c,
                body["code"].str_or(""),
                body["mode"].str() == Some("test"),
            );
            json_resp(&stream, &j)
        }
        ("POST", ["api", "defi", "start", id]) => match engine::defi_start(&c, id) {
            Ok(j) => json_resp(&stream, &j),
            Err(e) => err_resp(&stream, "400 Bad Request", &e),
        },
        ("POST", ["api", "defi", "check"]) => {
            let _g = ctx.cargo.lock();
            match engine::defi_check(&c, body["code"].str()) {
                Ok(j) => json_resp(&stream, &j),
                Err(e) => err_resp(&stream, "400 Bad Request", &e),
            }
        }
        ("POST", ["api", "lang", l]) => {
            if !engine::languages(&c).iter().any(|a| a == l) {
                return err_resp(&stream, "404 Not Found", "langue inconnue");
            }
            match engine::switch_lang(&c, l) {
                Ok(n) => json_resp(&stream, &Json::obj().with("ok", true).with("swapped", n)),
                Err(e) => err_resp(&stream, "500 Internal Server Error", &e),
            }
        }
        ("POST", ["api", "defi", "abandon"]) => {
            engine::defi_abandon(&c);
            json_resp(&stream, &Json::obj().with("ok", true))
        }
        ("GET", ["course", ..]) => {
            serve_file(&stream, &c.root.join("course"), &path["/course".len()..])
        }
        ("GET", _) => serve_file(&stream, &c.root.join("site"), &path),
        _ => err_resp(&stream, "404 Not Found", "route inconnue"),
    }
}
