// 🦀 tests4 — Tests reveal a bug
//
// This time, the tests are right… but the function has a bug!
// Read the failure message carefully ("left" and "right" values),
// then fix `inverser_mots` (reverse words).
//
// It must reverse the ORDER of the words, not the letters:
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
