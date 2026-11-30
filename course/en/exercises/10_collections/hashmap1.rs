// 🦀 hashmap1 — HashMap<K, V>
//
// A HashMap maps keys to values.
// The "entry" API is ideal for counting:
//     *map.entry(key).or_insert(0) += 1;
//
// `count_words` counts the occurrences of each word (separated by
// spaces), in lowercase.

use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, u32> {
    let mut account = HashMap::new();
    for word in text.split_whitespace() {
        // TODO
    }
    account
}

fn main() {
    println!("{:?}", count_words("the cat and the dog"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account() {
        let c = count_words("The cat and the dog and THE fish");
        assert_eq!(c["the"], 3);
        assert_eq!(c["and"], 2);
        assert_eq!(c["cat"], 1);
        assert_eq!(c.len(), 5);
    }

    #[test]
    fn empty() {
        assert!(count_words("").is_empty());
    }
}
