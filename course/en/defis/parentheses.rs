// ⏱️ Challenge: Balanced brackets
//
// ## Task
// Write `equilibre(s)` (balanced), which says whether the `()`, `[]` and `{}`
// in the text are properly paired: each opening one has a closing one of the
// same kind, in the right order.
// - Other characters are ignored.
// - An empty text is balanced.
//
// ## Examples
// ```
// equilibre("{[()()]}")                       → true
// equilibre("fn main() { let v = vec![1]; }") → true
// equilibre(")(")                             → false (closed before being opened)
// equilibre("([)]")                           → false (wrong order)
// equilibre("(")                              → false (never closed)
// ```
//
// ## Hint
// Use a stack (`Vec<char>`). An opening bracket: `push`. A closing one:
// `pop` must give back the matching opening bracket, otherwise it's false.
// At the end, the stack must be empty.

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
