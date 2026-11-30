// ⏱️ Défi : Le chiffre de César
//
// Décale chaque lettre ASCII (a-z, A-Z) de `decalage` positions dans
// l'alphabet, en revenant au début après z. La casse est conservée,
// les autres caractères sont inchangés.
// Indice : (c as u8 - b'a' + decalage) % 26 + b'a'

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
