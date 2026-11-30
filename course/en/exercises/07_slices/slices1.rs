// 🦀 slices1 — Slices
//
// A slice `&s[start..end]` is a view on part of a string
// or of an array, WITHOUT copying.
//
// `premier_mot` returns the first word of a sentence (up to the first
// space), or the whole sentence if there's no space.
// Hint: `s.find(' ')` returns `Option<usize>` (the position of the space).

fn premier_mot(s: &str) -> &str {
    // TODO
    ""
}

fn main() {
    println!("{}", premier_mot("bonjour le monde"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premiers_mots() {
        assert_eq!(premier_mot("bonjour le monde"), "bonjour");
        assert_eq!(premier_mot("Rust"), "Rust");
        assert_eq!(premier_mot(""), "");
    }
}
