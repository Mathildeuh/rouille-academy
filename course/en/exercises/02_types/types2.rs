// 🦀 types2 — Booleans and characters
//
// A Rust `char` represents ONE Unicode character (accents and emojis included),
// between single quotes: 'a', 'é', '🦀'.
//
// Complete `is_vowel`: it returns true for a, e, i, o, u, y
// (lowercase) and false otherwise. Hint: `match` with `|`,
// the `matches!` macro, or `"aeiouy".contains(c)`.

fn is_vowel(c: char) -> bool {
    // TODO
    false
}

fn main() {
    println!("{}", is_vowel('a'));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vowels() {
        for c in ['a', 'e', 'i', 'o', 'u', 'y'] {
            assert!(is_vowel(c), "{c} is a vowel");
        }
    }

    #[test]
    fn consonants() {
        for c in ['b', 'z', 'r', '🦀', '1'] {
            assert!(!is_vowel(c), "{c} is not a vowel");
        }
    }
}
