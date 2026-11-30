// ⏱️ Challenge: RLE compression
//
// ## Task
// Write `compress(s)`, which replaces each run of identical
// characters with its length followed by the character ("Run-Length Encoding").
// - A single character gives `1` followed by the character.
// - The count can go over 9: twelve `a`s give `12a`.
// - It works with any character, even an emoji.
//
// ## Examples
// ```
// compress("aaabccdddd") → "3a1b2c4d"
// compress("abc")        → "1a1b1c"
// compress("🦀🦀")       → "2🦀"
// compress("")           → ""
// ```
//
// ## Hint
// Go through `s.chars()`, remembering the current character and its count.
// When the character changes, add "count + character" to the result
// (`format!` or `push_str`). Don't forget the last run at the end!

fn compress(s: &str) -> String {
    todo!()
}

fn main() {
    println!("{}", compress("aaabccdddd"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compresses() {
        assert_eq!(compress("aaabccdddd"), "3a1b2c4d");
        assert_eq!(compress("abc"), "1a1b1c");
        assert_eq!(compress(""), "");
        assert_eq!(compress("🦀🦀"), "2🦀");
        assert_eq!(compress("aaaaaaaaaaaab"), "12a1b");
    }
}
