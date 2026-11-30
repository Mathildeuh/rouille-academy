// 🦀 generiques3 — Traits génériques et where
//
// Quand les contraintes s'allongent, la clause `where` rend la signature
// plus lisible :
//     fn f<T, U>(t: T, u: U) where T: Display + Clone, U: Debug { ... }
//
// Écris `resumer` : elle prend une tranche d'éléments affichables et
// renvoie leurs représentations séparées par ", ", entre crochets.
// Exemple : resumer(&[1, 2, 3]) == "[1, 2, 3]"
// Utilise une clause `where T: std::fmt::Display`.

// TODO : fn resumer<T>(elements: &[T]) -> String where ...

fn main() {
    println!("{}", resumer(&["a", "b"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resumes() {
        assert_eq!(resumer(&[1, 2, 3]), "[1, 2, 3]");
        assert_eq!(resumer(&["rust"]), "[rust]");
        assert_eq!(resumer::<f64>(&[]), "[]");
    }
}
