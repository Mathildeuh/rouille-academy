// 🦀 hashset1 — HashSet<T>
//
// Un HashSet est un ensemble : chaque valeur y est présente au plus une fois.
// Opérations d'ensemble : `a.intersection(&b)`, `a.union(&b)`,
// `a.difference(&b)`…
//
// `amis_communs` renvoie les amis présents dans les DEUX listes, triés
// par ordre alphabétique.

use std::collections::HashSet;

fn amis_communs(a: &[&str], b: &[&str]) -> Vec<String> {
    // TODO : crée deux HashSet, calcule leur intersection,
    //        transforme le résultat en Vec<String> trié.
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
