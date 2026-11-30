// 🦀 tests1 — Écrire un test
//
// Un test est une fonction annotée `#[test]`. Elle échoue si elle panique,
// par exemple quand une assertion est fausse :
//   - assert!(condition)
//   - assert_eq!(gauche, droite)   /   assert_ne!(gauche, droite)
//
// La fonction `est_majeur` est correcte. Mais les tests sont incomplets !
// Complète les trois assertions pour vérifier que :
//   - 18 ans → majeur
//   - 17 ans → pas majeur
//   - 40 ans → majeur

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
        assert!();
        assert!();
        assert_eq!();
    }
}
