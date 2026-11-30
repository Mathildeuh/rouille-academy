//! Petit serveur HTTP local (std uniquement) pour le site Rouille Academy.
//! Écoute uniquement sur 127.0.0.1 et refuse les requêtes venant d'autres origines.

use crate::course::Course;
use crate::engine;
use crate::json::Json;
use crate::progress::{self, Progress};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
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

/// Taille maximale d'une ligne (requête ou en-tête).
const MAX_LINE: u64 = 8 * 1024;
/// Taille maximale d'un corps de requête (le code d'un exercice).
const MAX_BODY: usize = 2_000_000;
/// Nombre maximal d'en-têtes.
const MAX_HEADERS: usize = 100;

/// Lit une ligne d'au plus `MAX_LINE` octets ; `None` si elle est trop longue ou illisible.
fn read_line_capped(r: &mut impl BufRead) -> Option<String> {
    let mut buf = vec![];
    r.take(MAX_LINE + 1).read_until(b'\n', &mut buf).ok()?;
    if buf.len() as u64 > MAX_LINE {
        return None;
    }
    String::from_utf8(buf).ok()
}

fn read_req(stream: impl Read) -> Option<Req> {
    let mut r = BufReader::new(stream);
    let line = read_line_capped(&mut r)?;
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    let mut headers = vec![];
    loop {
        let h = read_line_capped(&mut r)?;
        if h.is_empty() {
            break;
        }
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
        if headers.len() > MAX_HEADERS {
            return None;
        }
    }
    let len: usize = match headers.iter().find(|(k, _)| k == "content-length") {
        Some((_, v)) => v.parse().ok()?,
        None => 0,
    };
    if len > MAX_BODY {
        return None;
    }
    let mut body = vec![0; len];
    r.read_exact(&mut body).ok()?;
    Some(Req {
        method,
        path,
        headers,
        body: String::from_utf8(body).ok()?,
    })
}

/// Politique de sécurité du contenu : le site ne charge que ses propres fichiers.
/// Le site local n'appelle que sa propre API : le code est vérifié par cargo sur la machine.
/// Le hash autorise le seul script en ligne d'index.html (il ajoute la classe `js`).
pub const CSP: &str = "default-src 'self'; script-src 'self' 'sha256-Du+OJKJSbdUgz5nrHeWWINvez6XKDDU/tyj/5c2uvwo='; \
style-src 'self' https://fonts.googleapis.com; style-src-attr 'unsafe-inline'; font-src 'self' https://fonts.gstatic.com; \
img-src 'self' data:; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

fn head(status: &str, ctype: &str, len: usize) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {len}\r\nCache-Control: no-store\r\n\
X-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\n\
Cross-Origin-Opener-Policy: same-origin\r\nCross-Origin-Resource-Policy: same-origin\r\n\
Content-Security-Policy: {CSP}\r\nConnection: close\r\n\r\n"
    )
}

fn respond(mut s: &TcpStream, status: &str, ctype: &str, body: &[u8]) -> std::io::Result<()> {
    let head = head(status, ctype, body.len());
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

/// Le chemin relatif d'un fichier statique, ou `None` s'il pourrait sortir du dossier
/// (`..`, chemin absolu, lecteur Windows, octet nul, barre oblique inverse).
fn safe_rel(rel: &str) -> Option<PathBuf> {
    let rel = percent_decode(rel);
    if rel.contains(['\0', '\\', ':']) {
        return None;
    }
    let p = PathBuf::from(rel.trim_start_matches('/'));
    p.components()
        .all(|c| matches!(c, Component::Normal(_)))
        .then_some(p)
}

/// Sert un fichier statique en empêchant toute sortie du dossier autorisé.
fn serve_file(s: &TcpStream, base: &Path, rel: &str) -> std::io::Result<()> {
    let Some(rel_path) = safe_rel(rel) else {
        return err_resp(s, "403 Forbidden", "chemin interdit");
    };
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

/// Une requête POST doit porter du JSON : un simple formulaire HTML ne le peut pas.
fn content_ok(req: &Req) -> bool {
    req.method != "POST"
        || req.header("content-type").is_some_and(|t| {
            t.split(';')
                .next()
                .unwrap_or("")
                .trim()
                .eq_ignore_ascii_case("application/json")
        })
}

fn handle(stream: TcpStream, ctx: &Ctx) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(15)))?;
    let Some(req) = read_req(&stream) else {
        return Ok(());
    };
    if !origin_ok(&req, ctx.port) {
        return err_resp(&stream, "403 Forbidden", "origine refusée");
    }
    if !content_ok(&req) {
        return err_resp(&stream, "415 Unsupported Media Type", "JSON attendu");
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
        ("POST", ["api", "quiz", ch]) => match c.chapter(ch).filter(|x| x.quiz_len > 0) {
            Some(x) => {
                let total = x.quiz_len as u64;
                let j = engine::quiz(&c, ch, body["score"].u64_or(0).min(total), total);
                json_resp(&stream, &j)
            }
            None => err_resp(&stream, "404 Not Found", "quiz inconnu"),
        },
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

#[cfg(test)]
mod tests {
    use super::*;

    fn req(method: &str, headers: &[(&str, &str)]) -> Req {
        Req {
            method: method.into(),
            path: "/".into(),
            headers: headers
                .iter()
                .map(|(k, v)| (k.to_ascii_lowercase(), v.to_string()))
                .collect(),
            body: String::new(),
        }
    }

    #[test]
    fn origine_hote_attendu_seulement() {
        let port = 8080;
        assert!(origin_ok(&req("GET", &[("Host", "localhost:8080")]), port));
        assert!(origin_ok(&req("GET", &[("Host", "127.0.0.1:8080")]), port));
        assert!(origin_ok(
            &req(
                "POST",
                &[
                    ("Host", "localhost:8080"),
                    ("Origin", "http://localhost:8080")
                ]
            ),
            port
        ));
        // DNS rebinding : un autre nom d'hôte qui pointe vers 127.0.0.1.
        assert!(!origin_ok(
            &req("GET", &[("Host", "evil.example:8080")]),
            port
        ));
        assert!(!origin_ok(&req("GET", &[("Host", "localhost:9999")]), port));
        assert!(!origin_ok(&req("GET", &[]), port));
        // Requête d'un autre site (CSRF), d'un cadre isolé ou d'un fichier local.
        for o in [
            "https://evil.example",
            "http://localhost:8080.evil.example",
            "null",
            "http://localhost:9999",
        ] {
            assert!(
                !origin_ok(
                    &req("POST", &[("Host", "localhost:8080"), ("Origin", o)]),
                    port
                ),
                "{o}"
            );
        }
    }

    #[test]
    fn post_exige_du_json() {
        assert!(content_ok(&req("GET", &[])));
        assert!(content_ok(&req(
            "POST",
            &[("Content-Type", "application/json")]
        )));
        assert!(content_ok(&req(
            "POST",
            &[("Content-Type", "Application/JSON; charset=utf-8")]
        )));
        for t in [
            "text/plain",
            "application/x-www-form-urlencoded",
            "multipart/form-data",
            "application/jsonp",
        ] {
            assert!(!content_ok(&req("POST", &[("Content-Type", t)])), "{t}");
        }
        assert!(!content_ok(&req("POST", &[])));
    }

    #[test]
    fn chemins_statiques_confines() {
        assert_eq!(safe_rel("/app.js"), Some(PathBuf::from("app.js")));
        assert_eq!(
            safe_rel("/fr/ui.json"),
            Some(PathBuf::from("fr").join("ui.json"))
        );
        assert_eq!(safe_rel("/"), Some(PathBuf::new()));
        for bad in [
            "/../Cargo.toml",
            "/fr/../../secret",
            "/%2e%2e/Cargo.toml",
            "/%2E%2E%2fCargo.toml",
            "/..%5c..%5cwindows",
            "/..\\..\\windows",
            "/C:/Windows/win.ini",
            "/c:%5cwindows",
            "/app.js%00.png",
            "/./app.js",
        ] {
            assert_eq!(safe_rel(bad), None, "{bad}");
        }
    }

    #[test]
    fn decodage_pourcent() {
        assert_eq!(percent_decode("a%20b"), "a b");
        assert_eq!(percent_decode("%2e%2E"), "..");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%zz"), "%zz");
        assert_eq!(percent_decode("%e9t%C3%A9"), "\u{fffd}t\u{e9}");
    }

    #[test]
    fn requetes_bornees() {
        let ok = "POST /api/run HTTP/1.1\r\nHost: localhost:1\r\nContent-Length: 4\r\n\r\n{\"a\"";
        let r = read_req(ok.as_bytes()).expect("requête valide");
        assert_eq!(
            (r.method.as_str(), r.path.as_str(), r.body.as_str()),
            ("POST", "/api/run", "{\"a\"")
        );

        let long_line = format!("GET /{} HTTP/1.1\r\n\r\n", "a".repeat(10_000));
        assert!(read_req(long_line.as_bytes()).is_none());
        let long_header = format!("GET / HTTP/1.1\r\nX: {}\r\n\r\n", "a".repeat(10_000));
        assert!(read_req(long_header.as_bytes()).is_none());
        let many = format!("GET / HTTP/1.1\r\n{}\r\n", "X: y\r\n".repeat(200));
        assert!(read_req(many.as_bytes()).is_none());
        let big = "POST / HTTP/1.1\r\nContent-Length: 999999999\r\n\r\n";
        assert!(read_req(big.as_bytes()).is_none());
        let bad_len = "POST / HTTP/1.1\r\nContent-Length: -1\r\n\r\n";
        assert!(read_req(bad_len.as_bytes()).is_none());
        let short = "POST / HTTP/1.1\r\nContent-Length: 50\r\n\r\nabc";
        assert!(read_req(short.as_bytes()).is_none());
    }

    #[test]
    fn entetes_de_securite() {
        let h = head("200 OK", "text/html", 3);
        for want in [
            "X-Frame-Options: DENY",
            "X-Content-Type-Options: nosniff",
            "Referrer-Policy: no-referrer",
            "frame-ancestors 'none'",
            "object-src 'none'",
            "Cache-Control: no-store",
        ] {
            assert!(h.contains(want), "{want}");
        }
        assert!(!CSP.contains("unsafe-eval"));
        // Une seule ligne d'en-tête, sans retour à la ligne caché dans la politique.
        assert!(!CSP.contains(['\r', '\n']));
        assert!(!CSP.contains("script-src 'self' 'unsafe-inline'"));
    }
}
