// 🦀 chaines1 — String ou &str ?
//
// - `String` : une chaîne qui POSSÈDE son texte (sur le tas), modifiable.
// - `&str`   : une vue (empruntée) sur un texte, par exemple un littéral "abc".
//
// La fonction `presenter` doit renvoyer une NOUVELLE chaîne, donc une String.
// Corrige-la. Indices : `format!`, `.to_string()`, `String::from`.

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
