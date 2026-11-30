// ⏱️ Défi : Parenthèses équilibrées
//
// Vérifie que (), [] et {} sont correctement ouvertes et fermées,
// dans le bon ordre. Les autres caractères sont ignorés.
// Indice : une pile (Vec<char>) !

fn equilibre(s: &str) -> bool {
    todo!()
}

fn main() {
    println!("{}", equilibre("fn main() { let v = vec![1]; }"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equilibres() {
        assert!(equilibre(""));
        assert!(equilibre("()[]{}"));
        assert!(equilibre("fn main() { let v = vec![1]; }"));
        assert!(equilibre("{[()()]}"));
    }

    #[test]
    fn desequilibres() {
        assert!(!equilibre("("));
        assert!(!equilibre(")("));
        assert!(!equilibre("([)]"));
        assert!(!equilibre("{]"));
    }
}
