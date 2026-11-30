// 🦀 vec2 — Working with a vector
//
// Useful methods: `sort()`, `dedup()` (removes CONSECUTIVE duplicates),
// `retain(|x| condition)` (keeps what meets the condition),
// `contains(&x)`, `iter().max()`…
//
// `nettoyer` (clean up) gets scores and must:
//   1. remove the negative scores (invalid),
//   2. sort from smallest to largest,
//   3. remove the duplicates.

fn nettoyer(mut scores: Vec<i32>) -> Vec<i32> {
    // TODO
    scores
}

fn main() {
    println!("{:?}", nettoyer(vec![5, -1, 3, 5, 3, 10]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nettoie() {
        assert_eq!(nettoyer(vec![5, -1, 3, 5, 3, 10]), vec![3, 5, 10]);
        assert_eq!(nettoyer(vec![-3, -2]), Vec::<i32>::new());
        assert_eq!(nettoyer(vec![0, 0, 0]), vec![0]);
    }
}
