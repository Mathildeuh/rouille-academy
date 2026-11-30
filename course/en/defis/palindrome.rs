// ⏱️ Challenge: Palindrome
//
// ## Task
// Write `is_palindrome(sentence)`, which says whether the
// sentence reads the same from left to right and from right to left.
// - Ignore capitals: `"Kayak"` is a palindrome.
// - Ignore anything that's neither a letter nor a digit (spaces, commas…).
// - An empty sentence is a palindrome.
//
// ## Examples
// ```
// is_palindrome("kayak")                          → true
// is_palindrome("Was it a car or a cat I saw")    → true
// is_palindrome("rust")                           → false
// ```
//
// ## Hint
// Keep only the useful characters (`c.is_alphanumeric()`), in lowercase
// (`c.to_lowercase()`), in a `Vec<char>`. Then compare it with its reversed
// version (`.iter().rev()`).

fn is_palindrome(sentence: &str) -> bool {
    todo!()
}

fn main() {
    println!("{}", is_palindrome("Was it a car or a cat I saw"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yes() {
        assert!(is_palindrome("kayak"));
        assert!(is_palindrome("Was it a car or a cat I saw"));
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
        assert!(is_palindrome(""));
    }

    #[test]
    fn no() {
        assert!(!is_palindrome("rust"));
        assert!(!is_palindrome("ab"));
    }
}
