fn equilibre(s: &str) -> bool {
    let mut pile = Vec::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => pile.push(c),
            ')' | ']' | '}' => {
                let attendu = match c {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                if pile.pop() != Some(attendu) {
                    return false;
                }
            }
            _ => {}
        }
    }
    pile.is_empty()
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
