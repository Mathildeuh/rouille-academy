// 🦀 types2 — Booleans and characters (solution)

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

fn main() {
    println!("{}", is_vowel('a'));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vowels() {
        for c in ['a', 'e', 'i', 'o', 'u', 'y'] {
            assert!(is_vowel(c), "{c} is a vowel");
        }
    }

    #[test]
    fn consonants() {
        for c in ['b', 'z', 'r', '🦀', '1'] {
            assert!(!is_vowel(c), "{c} is not a vowel");
        }
    }
}
