//! Affichage terminal : couleurs ANSI, barres de progression, retour à la ligne.

use std::sync::OnceLock;

pub const RED: &str = "31";
pub const GREEN: &str = "32";
pub const YELLOW: &str = "33";
pub const MAGENTA: &str = "35";
pub const CYAN: &str = "36";
pub const BOLD: &str = "1";
pub const DIM: &str = "2";

static COLOR: OnceLock<bool> = OnceLock::new();

pub fn init_terminal() {
    let json = std::env::args().any(|a| a == "--json");
    let on = !json && std::env::var_os("NO_COLOR").is_none();
    #[cfg(windows)]
    if on {
        enable_vt();
    }
    let _ = COLOR.set(on);
}

#[cfg(windows)]
fn enable_vt() {
    use std::ffi::c_void;
    unsafe extern "system" {
        fn GetStdHandle(n: u32) -> *mut c_void;
        fn GetConsoleMode(h: *mut c_void, m: *mut u32) -> i32;
        fn SetConsoleMode(h: *mut c_void, m: u32) -> i32;
        fn SetConsoleOutputCP(cp: u32) -> i32;
    }
    // SAFETY: appels Win32 simples sur le handle de sortie standard.
    unsafe {
        SetConsoleOutputCP(65001);
        let h = GetStdHandle((-11i32) as u32);
        let mut mode = 0;
        if GetConsoleMode(h, &mut mode) != 0 {
            SetConsoleMode(h, mode | 0x0004);
        }
    }
}

pub fn paint(s: &str, code: &str) -> String {
    if *COLOR.get().unwrap_or(&false) {
        format!("\x1b[{code}m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn bar(v: u64, max: u64, width: usize) -> String {
    let filled = if max == 0 {
        0
    } else {
        ((v.min(max) as f64 / max as f64) * width as f64).round() as usize
    };
    paint(&"█".repeat(filled), YELLOW) + &paint(&"░".repeat(width - filled), DIM)
}

pub fn stars(n: u32) -> String {
    paint(&format!("{:<5}", "★".repeat(n.min(5) as usize)), YELLOW)
}

pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![];
    for para in text.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            if !cur.is_empty() && cur.chars().count() + word.chars().count() + 1 > width {
                lines.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        lines.push(cur);
    }
    lines
}
