// 🦀 iter3 — Adaptateurs avancés (solution)

/// Produit scalaire : somme des a[i] * b[i].
fn produit_scalaire(a: &[i32], b: &[i32]) -> i32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Le mot le plus long (le premier en cas d'égalité), ou None.
fn mot_le_plus_long(texte: &str) -> Option<&str> {
    // max_by_key garde le DERNIER maximum : on parcourt donc à l'envers.
    texte.split_whitespace().rev().max_by_key(|m| m.chars().count())
}

/// Les n derniers éléments, dans l'ordre inverse.
fn derniers_inverses(v: &[i32], n: usize) -> Vec<i32> {
    v.iter().rev().take(n).copied().collect()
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
