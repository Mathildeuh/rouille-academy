// 🦀 iter3 — Adaptateurs avancés
//
// Quelques adaptateurs bien pratiques :
//   - `enumerate()`  : (indice, élément)
//   - `zip(autre)`   : parcourt deux itérateurs côte à côte
//   - `take(n)`, `skip(n)`, `rev()`
//   - `max_by_key(|x| ...)`, `position(|x| ...)`, `any`, `all`
//
// Complète les trois fonctions, chacune en UNE chaîne d'itérateurs.

/// Produit scalaire : somme des a[i] * b[i].
fn produit_scalaire(a: &[i32], b: &[i32]) -> i32 {
    todo!()
}

/// Le mot le plus long (le premier en cas d'égalité), ou None.
fn mot_le_plus_long(texte: &str) -> Option<&str> {
    todo!()
}

/// Les n derniers éléments, dans l'ordre inverse.
fn derniers_inverses(v: &[i32], n: usize) -> Vec<i32> {
    todo!()
}

fn main() {
    println!("{}", produit_scalaire(&[1, 2, 3], &[4, 5, 6]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalaire() {
        assert_eq!(produit_scalaire(&[1, 2, 3], &[4, 5, 6]), 32);
        assert_eq!(produit_scalaire(&[], &[]), 0);
    }

    #[test]
    fn plus_long() {
        assert_eq!(mot_le_plus_long("le crabe aime rouille"), Some("rouille"));
        assert_eq!(mot_le_plus_long("abc def"), Some("abc"));
        assert_eq!(mot_le_plus_long("   "), None);
    }

    #[test]
    fn derniers() {
        assert_eq!(derniers_inverses(&[1, 2, 3, 4, 5], 2), vec![5, 4]);
        assert_eq!(derniers_inverses(&[1], 3), vec![1]);
    }
}
