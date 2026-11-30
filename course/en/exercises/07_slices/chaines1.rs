// 🦀 chaines1 — String or &str?
//
// - `String`: a string that OWNS its text (on the heap), can change.
// - `&str`  : a (borrowed) view on some text, for example a literal "abc".
//
// The `presenter` (introduce) function must return a NEW string, so a String.
// Fix it. Hints: `format!`, `.to_string()`, `String::from`.

fn presenter(prenom: &str, age: u32) -> &str {
    "Je m'appelle " + prenom + " et j'ai " + age + " ans"
}

fn main() {
    println!("{}", presenter("Ferris", 8));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presentation() {
        assert_eq!(presenter("Ferris", 8), "Je m'appelle Ferris et j'ai 8 ans");
    }
}
