// 🦀 tests4 — Tests reveal a bug (solution)

fn reverse_words(sentence: &str) -> String {
    sentence.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}

fn main() {
    println!("{}", reverse_words("the crab dances"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverses_order() {
        assert_eq!(reverse_words("the crab dances"), "dances crab the");
    }

    #[test]
    fn multiple_spaces() {
        assert_eq!(reverse_words("  one   two "), "two one");
    }

    #[test]
    fn single_word() {
        assert_eq!(reverse_words("Rust"), "Rust");
    }
}
