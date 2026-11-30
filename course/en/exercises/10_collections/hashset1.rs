// 🦀 hashset1 — HashSet<T>
//
// A HashSet is a set: each value appears in it at most once.
// Set operations: `a.intersection(&b)`, `a.union(&b)`,
// `a.difference(&b)`…
//
// `amis_communs` (mutual friends) returns the friends present in BOTH lists, sorted
// in alphabetical order.

use std::collections::HashSet;

fn amis_communs(a: &[&str], b: &[&str]) -> Vec<String> {
    // TODO: create two HashSets, compute their intersection,
    //       turn the result into a sorted Vec<String>.
    vec![]
}

fn main() {
    println!("{:?}", amis_communs(&["léa", "max", "zoé"], &["zoé", "tom", "léa"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn communs() {
        assert_eq!(amis_communs(&["léa", "max", "zoé"], &["zoé", "tom", "léa"]), vec!["léa", "zoé"]);
        assert_eq!(amis_communs(&["a", "a"], &["a"]), vec!["a"]);
        assert!(amis_communs(&["a"], &["b"]).is_empty());
    }
}
