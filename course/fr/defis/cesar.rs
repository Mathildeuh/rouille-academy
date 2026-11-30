// ⏱️ Défi : Le chiffre de César
//
// ## Énoncé
// Écris `cesar(texte, decalage)`, qui chiffre le texte en décalant chaque
// lettre de `decalage` places dans l'alphabet.
// - Après `z`, on repart à `a` : `x` décalé de 3 donne `a`.
// - Les majuscules restent majuscules, les minuscules restent minuscules.
// - Tout le reste (espaces, chiffres, ponctuation, accents) ne bouge pas.
//
// ## Exemples
// ```
// cesar("abc", 1)               → "bcd"
// cesar("xyz", 3)               → "abc"
// cesar("Bonjour, Ferris !", 3) → "Erqmrxu, Ihuulv !"
// ```
//
// ## Piste
// Parcours `texte.chars()`. Pour une minuscule `c` :
// `((c as u8 - b'a' + decalage) % 26 + b'a') as char`.
// Même chose avec `b'A'` pour les majuscules (`c.is_ascii_lowercase()`,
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
