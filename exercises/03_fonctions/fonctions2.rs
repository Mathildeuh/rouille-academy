// 🦀 fonctions2 — Valeur de retour
//
// La dernière EXPRESSION d'une fonction est sa valeur de retour.
// Attention : ajouter un `;` transforme l'expression en INSTRUCTION,
// qui ne renvoie rien (le type « vide » `()`).
// Un seul caractère est en trop ici…

fn est_pair(n: i32) -> bool {
    n % 2 == 0;
}

fn main() {
    println!("{}", est_pair(4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_et_impairs() {
        assert!(est_pair(4));
        assert!(!est_pair(7));
        assert!(est_pair(0));
    }
}
