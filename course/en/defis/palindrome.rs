// ⏱️ Challenge: Palindrome
//
// ## Task
// Write `est_palindrome(phrase)` ("is palindrome"), which says whether the
// sentence reads the same from left to right and from right to left.
// - Ignore capitals: `"Kayak"` is a palindrome.
// - Ignore anything that's neither a letter nor a digit (spaces, commas…).
// - An empty sentence is a palindrome.
//
// ## Examples
// ```
// est_palindrome("kayak")                          → true
// est_palindrome("Was it a car or a cat I saw")    → true
// est_palindrome("rust")                           → false
// ```
//
// ## Hint
// Keep only the useful characters (`c.is_alphanumeric()`), in lowercase
// (`c.to_lowercase()`), in a `Vec<char>`. Then compare it with its reversed
// version (`.iter().rev()`).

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
