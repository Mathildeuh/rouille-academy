// ⏱️ Défi : Anagrammes
//
// Deux mots sont des anagrammes s'ils utilisent exactement les mêmes lettres
// (sans tenir compte de la casse ni des espaces).
// Un mot n'est pas l'anagramme de lui-même.

fn sont_anagrammes(a: &str, b: &str) -> bool {
    todo!()
}

fn main() {
    println!("{}", sont_anagrammes("chien", "niche"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oui() {
        assert!(sont_anagrammes("chien", "niche"));
        assert!(sont_anagrammes("Marie", "aimer"));
        assert!(sont_anagrammes("la crise", "le crisa"));
    }

    #[test]
    fn non() {
        assert!(!sont_anagrammes("chien", "chat"));
        assert!(!sont_anagrammes("aab", "abb"));
        assert!(!sont_anagrammes("rust", "Rust"));
    }
}
