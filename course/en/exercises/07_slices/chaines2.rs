// 🦀 chaines2 — Unicode and characters
//
// A Rust String is UTF-8: "é" takes 2 bytes, "🦀" 4 bytes.
// So you can't index `s[0]`! You go through `s.chars()` instead.
//
// `capitaliser` capitalises the first letter: "élan" → "Élan".
// The current code tries to add a char and a &str…
// Hint: `premier.to_uppercase()` returns an iterator; you can
// turn it into a String with `.collect::<String>()` or use `format!`.

fn capitaliser(s: &str) -> String {
    let mut lettres = s.chars();
    match lettres.next() {
        None => String::new(),
        Some(premier) => premier + lettres.as_str(),
    }
}

fn main() {
    println!("{}", capitaliser("ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitalise() {
        assert_eq!(capitaliser("ferris"), "Ferris");
        assert_eq!(capitaliser("élan"), "Élan");
        assert_eq!(capitaliser(""), "");
        assert_eq!(capitaliser("🦀 crabe"), "🦀 crabe");
    }
}
