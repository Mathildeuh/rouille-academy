// ⏱️ Challenge: RLE compression
//
// ## Task
// Write `compresser(s)` (compress), which replaces each run of identical
// characters with its length followed by the character ("Run-Length Encoding").
// - A single character gives `1` followed by the character.
// - The count can go over 9: twelve `a`s give `12a`.
// - It works with any character, even an emoji.
//
// ## Examples
// ```
// compresser("aaabccdddd") → "3a1b2c4d"
// compresser("abc")        → "1a1b1c"
// compresser("🦀🦀")       → "2🦀"
// compresser("")           → ""
// ```
//
// ## Hint
// Go through `s.chars()`, remembering the current character and its count.
// When the character changes, add "count + character" to the result
// (`format!` or `push_str`). Don't forget the last run at the end!

fn compresser(s: &str) -> String {
    todo!()
}

fn main() {
    println!("{}", compresser("aaabccdddd"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compresse() {
        assert_eq!(compresser("aaabccdddd"), "3a1b2c4d");
        assert_eq!(compresser("abc"), "1a1b1c");
        assert_eq!(compresser(""), "");
        assert_eq!(compresser("🦀🦀"), "2🦀");
        assert_eq!(compresser("aaaaaaaaaaaab"), "12a1b");
    }
}
