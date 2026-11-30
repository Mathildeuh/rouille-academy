// ⏱️ Challenge: Balanced brackets
//
// ## Task
// Write `balanced(s)`, which says whether the `()`, `[]` and `{}`
// in the text are properly paired: each opening one has a closing one of the
// same kind, in the right order.
// - Other characters are ignored.
// - An empty text is balanced.
//
// ## Examples
// ```
// balanced("{[()()]}")                       → true
// balanced("fn main() { let v = vec![1]; }") → true
// balanced(")(")                             → false (closed before being opened)
// balanced("([)]")                           → false (wrong order)
// balanced("(")                              → false (never closed)
// ```
//
// ## Hint
// Use a stack (`Vec<char>`). An opening bracket: `push`. A closing one:
// `pop` must give back the matching opening bracket, otherwise it's false.
// At the end, the stack must be empty.

fn balanced(s: &str) -> bool {
    todo!()
}

fn main() {
    println!("{}", balanced("fn main() { let v = vec![1]; }"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_cases() {
        assert!(balanced(""));
        assert!(balanced("()[]{}"));
        assert!(balanced("fn main() { let v = vec![1]; }"));
        assert!(balanced("{[()()]}"));
    }

    #[test]
    fn unbalanced() {
        assert!(!balanced("("));
        assert!(!balanced(")("));
        assert!(!balanced("([)]"));
        assert!(!balanced("{]"));
    }
}
