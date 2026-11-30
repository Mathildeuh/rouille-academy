// 🦀 types2 — Booléens et caractères (solution)

fn est_voyelle(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

fn main() {
    println!("{}", est_voyelle('a'));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voyelles() {
        for c in ['a', 'e', 'i', 'o', 'u', 'y'] {
            assert!(est_voyelle(c), "{c} est une voyelle");
        }
    }

    #[test]
    fn consonnes() {
        for c in ['b', 'z', 'r', '🦀', '1'] {
            assert!(!est_voyelle(c), "{c} n'est pas une voyelle");
        }
    }
}
