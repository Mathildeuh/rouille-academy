// ⏱️ Challenge: Most frequent words
//
// ## Task
// Write `top_words(text, n)`, which returns the `n` most frequent
// words of the text, with how many times they appear: `Vec<(word, count)>`.
// - Words are separated by spaces and counted in lowercase.
// - Remove the punctuation `.` `,` `!` `?` stuck to the words.
// - From most to least frequent; on a tie, in alphabetical order.
// - If there are fewer than `n` different words, return them all. Empty text: `[]`.
//
// ## Examples
// ```
// top_words("The cat and the dog, and THE fish!", 2)
//   → [("the", 3), ("and", 2)]
// top_words("b a c b a c d", 3)
//   → [("a", 2), ("b", 2), ("c", 2)]
// ```
//
// ## Hint
// Count with a `HashMap<String, usize>` (`*account.entry(word).or_insert(0) += 1`).
// Put the result in a `Vec`, sort with `sort_by`: count descending
// (`b.1.cmp(&a.1)`), then word ascending (`.then(a.0.cmp(&b.0))`). Keep `n` items.

fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    todo!()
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
