// 🦀 tests4 — Les tests révèlent un bug
//
// Cette fois, les tests sont justes… mais la fonction a un bug !
// Lis attentivement le message d'échec (valeurs « left » et « right »),
// puis corrige `inverser_mots`.
//
// Elle doit inverser l'ORDRE des mots, pas les lettres :
//   "le crabe danse" → "danse crabe le"

fn inverser_mots(phrase: &str) -> String {
    phrase.chars().rev().collect()
}

fn main() {
    println!("{}", inverser_mots("le crabe danse"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_l_ordre() {
        assert_eq!(inverser_mots("le crabe danse"), "danse crabe le");
    }

    #[test]
    fn espaces_multiples() {
        assert_eq!(inverser_mots("  un   deux "), "deux un");
    }

    #[test]
    fn un_seul_mot() {
        assert_eq!(inverser_mots("Rust"), "Rust");
    }
}
