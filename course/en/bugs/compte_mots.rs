// Bug of the day: Counting words
//
// `count_words` tells how many times each word appears in the text.
// This code does not compile. Fix it without touching the tests.

use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<&str, u32> {
    let mut seen = HashMap::new();
    for word in text.split_whitespace() {
        let n = seen.get(word);
        seen.insert(word, n + 1);
    }
    seen
}

fn main() {
    println!("{:?}", count_words("the crab and the iron"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        let c = count_words("the crab and the iron");
        assert_eq!(c["the"], 2);
        assert_eq!(c["crab"], 1);
        assert_eq!(c.len(), 4);
    }
}
