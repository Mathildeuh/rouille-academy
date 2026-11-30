use std::collections::HashMap;

fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    let mut account: HashMap<String, usize> = HashMap::new();
    for word in text.split_whitespace() {
        let word: String = word.chars().filter(|c| !".,!?".contains(*c)).collect::<String>().to_lowercase();
        if !word.is_empty() {
            *account.entry(word).or_insert(0) += 1;
        }
    }
    let mut v: Vec<(String, usize)> = account.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.truncate(n);
    v
}

fn main() {
    println!("{:?}", top_words("the cat and the dog and the fish", 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top() {
        assert_eq!(
            top_words("The cat and the dog, and THE fish!", 2),
            vec![("the".to_string(), 3), ("and".to_string(), 2)]
        );
    }

    #[test]
    fn alphabetical_ties() {
        assert_eq!(
            top_words("b a c b a c d", 3),
            vec![("a".to_string(), 2), ("b".to_string(), 2), ("c".to_string(), 2)]
        );
        assert!(top_words("", 3).is_empty());
    }
}
