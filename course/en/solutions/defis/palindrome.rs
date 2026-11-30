fn is_palindrome(sentence: &str) -> bool {
    let letters: Vec<char> = sentence
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect();
    letters.iter().eq(letters.iter().rev())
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
