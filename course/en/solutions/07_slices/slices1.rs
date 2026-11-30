// 🦀 slices1 — Slices (solution)

fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
}

fn main() {
    println!("{}", first_word("hello the world"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_words() {
        assert_eq!(first_word("hello the world"), "hello");
        assert_eq!(first_word("Rust"), "Rust");
        assert_eq!(first_word(""), "");
    }
}
