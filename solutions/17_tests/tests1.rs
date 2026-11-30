// 🦀 tests1 — Écrire un test (solution)

fn est_majeur(age: u32) -> bool {
    age >= 18
}

fn main() {
    println!("{}", est_majeur(18));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn majorite() {
        assert!(est_majeur(18));
        assert!(!est_majeur(17));
        assert_eq!(est_majeur(40), true);
    }
}
