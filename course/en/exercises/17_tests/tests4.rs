// 🦀 tests4 — Tests reveal a bug
//
// This time, the tests are right… but the function has a bug!
// Read the failure message carefully ("left" and "right" values),
// then fix `reverse_words`.
//
// It must reverse the ORDER of the words, not the letters:
//   "the crab dances" → "dances crab the"

fn reverse_words(sentence: &str) -> String {
    sentence.chars().rev().collect()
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
