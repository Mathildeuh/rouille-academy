// ⏱️ Challenge: Caesar cipher
//
// ## Task
// Write `caesar(text, shift)`, which encrypts the text by
// shifting each letter `shift` places along the alphabet.
// - After `z`, start again at `a`: `x` shifted by 3 gives `a`.
// - Capitals stay capitals, lowercase letters stay lowercase.
// - Everything else (spaces, digits, punctuation, accents) stays put.
//
// ## Examples
// ```
// caesar("abc", 1)              → "bcd"
// caesar("xyz", 3)              → "abc"
// caesar("Hello, Ferris!", 3)   → "Khoor, Ihuulv!"
// ```
//
// ## Hint
// Go through `text.chars()`. For a lowercase `c`:
// `((c as u8 - b'a' + shift) % 26 + b'a') as char`.
// Same thing with `b'A'` for capitals (`c.is_ascii_lowercase()`,
// `c.is_ascii_uppercase()`).

fn caesar(text: &str, shift: u8) -> String {
    todo!()
}

fn main() {
    println!("{}", caesar("Hello, Ferris!", 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digit() {
        assert_eq!(caesar("abc", 1), "bcd");
        assert_eq!(caesar("xyz", 3), "abc");
        assert_eq!(caesar("Hello, Ferris!", 3), "Khoor, Ihuulv!");
    }

    #[test]
    fn round_trip() {
        assert_eq!(caesar(&caesar("Rust 2024", 7), 19), "Rust 2024");
    }
}
