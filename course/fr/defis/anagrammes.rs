// ⏱️ Défi : Anagrammes
//
// ## Énoncé
// Écris `sont_anagrammes(a, b)`, qui dit si les deux textes utilisent
// exactement les mêmes lettres, chacune le même nombre de fois.
// - Ignore les majuscules et les espaces.
// - Un mot n'est pas l'anagramme de lui-même : `"rust"` et `"Rust"` → `false`.
//
// ## Exemples
// ```
// sont_anagrammes("chien", "niche") → true
// sont_anagrammes("Marie", "aimer") → true
// sont_anagrammes("aab", "abb")     → false (pas autant de a et de b)
// sont_anagrammes("rust", "Rust")   → false (c'est le même mot)
// ```
//
// ## Piste
// Mets chaque texte en minuscules sans espaces. S'ils sont égaux, c'est le
// même mot. Sinon, trie leurs lettres (`Vec<char>` puis `.sort()`) et compare.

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
