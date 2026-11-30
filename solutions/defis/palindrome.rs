fn est_palindrome(phrase: &str) -> bool {
    let lettres: Vec<char> = phrase
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect();
    lettres.iter().eq(lettres.iter().rev())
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
