// Bug of the day: First letter
//
// `first_letter` returns the first letter of the word, if there is one.
// This code does not compile. Fix it without touching the tests.

fn first_letter(word: &str) -> char {
    word.chars().next()
}

fn main() {
    println!("{:?}", first_letter("crab"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(first_letter("crab"), Some('c'));
        assert_eq!(first_letter(""), None);
    }
}
