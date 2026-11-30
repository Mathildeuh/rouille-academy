// 🦀 types2 — Booléens et caractères
//
// Un `char` Rust représente UN caractère Unicode (accents et emojis compris),
// entre apostrophes simples : 'a', 'é', '🦀'.
//
// Complète `est_voyelle` : elle renvoie true pour a, e, i, o, u, y
// (en minuscules) et false sinon. Indice : `match` avec `|`,
// la macro `matches!`, ou `"aeiouy".contains(c)`.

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
