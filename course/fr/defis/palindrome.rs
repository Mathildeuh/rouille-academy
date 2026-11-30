// ⏱️ Défi : Palindrome
//
// ## Énoncé
// Écris `est_palindrome(phrase)`, qui dit si la phrase se lit pareil
// de gauche à droite et de droite à gauche.
// - Ignore les majuscules : `"Kayak"` est un palindrome.
// - Ignore tout ce qui n'est ni une lettre ni un chiffre (espaces, virgules…).
// - Une phrase vide est un palindrome.
//
// ## Exemples
// ```
// est_palindrome("kayak")                        → true
// est_palindrome("Esope reste ici et se repose") → true
// est_palindrome("rust")                         → false
// ```
//
// ## Piste
// Garde seulement les caractères utiles (`c.is_alphanumeric()`), en minuscules
// (`c.to_lowercase()`), dans un `Vec<char>`. Compare-le ensuite à sa version
// à l'envers (`.iter().rev()`).

fn est_palindrome(phrase: &str) -> bool {
    todo!()
}

fn main() {
    println!("{}", est_palindrome("Esope reste ici et se repose"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oui() {
        assert!(est_palindrome("kayak"));
        assert!(est_palindrome("Esope reste ici et se repose"));
        assert!(est_palindrome("A man, a plan, a canal: Panama"));
        assert!(est_palindrome(""));
    }

    #[test]
    fn non() {
        assert!(!est_palindrome("rust"));
        assert!(!est_palindrome("ab"));
    }
}
