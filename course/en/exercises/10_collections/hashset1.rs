// 🦀 hashset1 — HashSet<T>
//
// A HashSet is a set: each value appears in it at most once.
// Set operations: `a.intersection(&b)`, `a.union(&b)`,
// `a.difference(&b)`…
//
// `common_friends` returns the friends present in BOTH lists, sorted
// in alphabetical order.

use std::collections::HashSet;

fn common_friends(a: &[&str], b: &[&str]) -> Vec<String> {
    // TODO: create two HashSets, compute their intersection,
    //       turn the result into a sorted Vec<String>.
    vec![]
}

fn main() {
    println!("{:?}", common_friends(&["léa", "max", "zoé"], &["zoé", "tom", "léa"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common() {
        assert_eq!(common_friends(&["léa", "max", "zoé"], &["zoé", "tom", "léa"]), vec!["léa", "zoé"]);
        assert_eq!(common_friends(&["a", "a"], &["a"]), vec!["a"]);
        assert!(common_friends(&["a"], &["b"]).is_empty());
    }
}
