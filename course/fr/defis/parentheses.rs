// ⏱️ Défi : Parenthèses équilibrées
//
// ## Énoncé
// Écris `equilibre(s)`, qui dit si les `()`, `[]` et `{}` du texte sont bien
// appariés : chaque ouvrante a sa fermante du même type, dans le bon ordre.
// - Les autres caractères sont ignorés.
// - Un texte vide est équilibré.
//
// ## Exemples
// ```
// equilibre("{[()()]}")                       → true
// equilibre("fn main() { let v = vec![1]; }") → true
// equilibre(")(")                             → false (fermée avant d'être ouverte)
// equilibre("([)]")                           → false (mauvais ordre)
// equilibre("(")                              → false (jamais fermée)
// ```
//
// ## Piste
// Utilise une pile (`Vec<char>`). Une ouvrante : `push`. Une fermante :
// `pop` doit rendre l'ouvrante correspondante, sinon c'est faux.
// À la fin, la pile doit être vide.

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
