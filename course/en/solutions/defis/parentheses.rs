fn balanced(s: &str) -> bool {
    let mut stack = Vec::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => stack.push(c),
            ')' | ']' | '}' => {
                let wanted = match c {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                if stack.pop() != Some(wanted) {
                    return false;
                }
            }
            _ => {}
        }
    }
    stack.is_empty()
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
