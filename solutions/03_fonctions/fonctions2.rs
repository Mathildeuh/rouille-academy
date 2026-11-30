// 🦀 fonctions2 — Valeur de retour (solution)

fn est_pair(n: i32) -> bool {
    n % 2 == 0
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
