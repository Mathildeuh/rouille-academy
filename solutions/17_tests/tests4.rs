// 🦀 tests4 — Les tests révèlent un bug (solution)

fn inverser_mots(phrase: &str) -> String {
    phrase.split_whitespace().rev().collect::<Vec<_>>().join(" ")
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
