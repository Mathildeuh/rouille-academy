// 🦀 chaines2 — Unicode and characters
//
// A Rust String is UTF-8: "é" takes 2 bytes, "🦀" 4 bytes.
// So you can't index `s[0]`! You go through `s.chars()` instead.
//
// `capitalize` capitalises the first letter: "élan" → "Élan".
// The current code tries to add a char and a &str…
// Hint: `first.to_uppercase()` returns an iterator; you can
// turn it into a String with `.collect::<String>()` or use `format!`.

fn capitalize(s: &str) -> String {
    let mut letters = s.chars();
    match letters.next() {
        None => String::new(),
        Some(first) => first + letters.as_str(),
    }
}

fn main() {
    println!("{}", capitalize("ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitalizes() {
        assert_eq!(capitalize("ferris"), "Ferris");
        assert_eq!(capitalize("élan"), "Élan");
        assert_eq!(capitalize(""), "");
        assert_eq!(capitalize("🦀 crab"), "🦀 crab");
    }
}
