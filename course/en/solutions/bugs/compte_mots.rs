// Bug of the day: Counting words (solution)

use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<&str, u32> {
    let mut seen = HashMap::new();
    for word in text.split_whitespace() {
        *seen.entry(word).or_insert(0) += 1;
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
