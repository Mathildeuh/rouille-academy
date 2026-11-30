// ⏱️ Défi : Palindrome
//
// Une phrase est un palindrome si elle se lit pareil dans les deux sens,
// en ignorant la casse, les espaces et la ponctuation
// (ne garde que les caractères alphanumériques : `c.is_alphanumeric()`).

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
