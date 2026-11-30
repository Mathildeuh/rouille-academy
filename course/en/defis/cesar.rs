// ⏱️ Challenge: Caesar cipher
//
// ## Task
// Write `cesar(texte, decalage)` (text, shift), which encrypts the text by
// shifting each letter `decalage` places along the alphabet.
// - After `z`, start again at `a`: `x` shifted by 3 gives `a`.
// - Capitals stay capitals, lowercase letters stay lowercase.
// - Everything else (spaces, digits, punctuation, accents) stays put.
//
// ## Examples
// ```
// cesar("abc", 1)              → "bcd"
// cesar("xyz", 3)              → "abc"
// cesar("Hello, Ferris!", 3)   → "Khoor, Ihuulv!"
// ```
//
// ## Hint
// Go through `texte.chars()`. For a lowercase `c`:
// `((c as u8 - b'a' + decalage) % 26 + b'a') as char`.
// Same thing with `b'A'` for capitals (`c.is_ascii_lowercase()`,
// `c.is_ascii_uppercase()`).

fn cesar(texte: &str, decalage: u8) -> String {
    todo!()
}

fn main() {
    println!("{}", cesar("Bonjour, Ferris !", 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chiffre() {
        assert_eq!(cesar("abc", 1), "bcd");
        assert_eq!(cesar("xyz", 3), "abc");
        assert_eq!(cesar("Bonjour, Ferris !", 3), "Erqmrxu, Ihuulv !");
    }

    #[test]
    fn aller_retour() {
        assert_eq!(cesar(&cesar("Rust 2024", 7), 19), "Rust 2024");
    }
}
