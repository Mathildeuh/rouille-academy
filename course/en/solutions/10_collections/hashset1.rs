// 🦀 hashset1 — HashSet<T> (solution)

use std::collections::HashSet;

fn common_friends(a: &[&str], b: &[&str]) -> Vec<String> {
    let sa: HashSet<&str> = a.iter().copied().collect();
    let sb: HashSet<&str> = b.iter().copied().collect();
    let mut common: Vec<String> = sa.intersection(&sb).map(|s| s.to_string()).collect();
    common.sort();
    common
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
