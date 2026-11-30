// 🦀 types2 — Booleans and characters
//
// A Rust `char` represents ONE Unicode character (accents and emojis included),
// between single quotes: 'a', 'é', '🦀'.
//
// Complete `est_voyelle` (is vowel): it returns true for a, e, i, o, u, y
// (lowercase) and false otherwise. Hint: `match` with `|`,
// the `matches!` macro, or `"aeiouy".contains(c)`.

fn est_voyelle(c: char) -> bool {
    // TODO
    false
}

fn main() {
    println!("{}", est_voyelle('a'));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voyelles() {
        for c in ['a', 'e', 'i', 'o', 'u', 'y'] {
            assert!(est_voyelle(c), "{c} est une voyelle");
        }
    }

    #[test]
    fn consonnes() {
        for c in ['b', 'z', 'r', '🦀', '1'] {
            assert!(!est_voyelle(c), "{c} n'est pas une voyelle");
        }
    }
}
