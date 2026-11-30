// 🦀 hashset1 — HashSet<T> (solution)

use std::collections::HashSet;

fn amis_communs(a: &[&str], b: &[&str]) -> Vec<String> {
    let sa: HashSet<&str> = a.iter().copied().collect();
    let sb: HashSet<&str> = b.iter().copied().collect();
    let mut communs: Vec<String> = sa.intersection(&sb).map(|s| s.to_string()).collect();
    communs.sort();
    communs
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
