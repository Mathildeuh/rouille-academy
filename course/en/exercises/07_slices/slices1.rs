// 🦀 slices1 — Slices
//
// A slice `&s[start..end]` is a view on part of a string
// or of an array, WITHOUT copying.
//
// `first_word` returns the first word of a sentence (up to the first
// space), or the whole sentence if there's no space.
// Hint: `s.find(' ')` returns `Option<usize>` (the position of the space).

fn first_word(s: &str) -> &str {
    // TODO
    ""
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
