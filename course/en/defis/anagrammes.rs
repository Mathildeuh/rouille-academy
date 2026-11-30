// ⏱️ Challenge: Anagrams
//
// ## Task
// Write `sont_anagrammes(a, b)` ("are anagrams"), which says whether the two
// texts use exactly the same letters, each the same number of times.
// - Ignore capitals and spaces.
// - A word isn't an anagram of itself: `"rust"` and `"Rust"` → `false`.
//
// ## Examples
// ```
// sont_anagrammes("listen", "silent") → true
// sont_anagrammes("Elbow", "below")   → true
// sont_anagrammes("aab", "abb")       → false (not as many a's and b's)
// sont_anagrammes("rust", "Rust")     → false (it's the same word)
// ```
//
// ## Hint
// Put each text in lowercase without spaces. If they're equal, it's the
// same word. Otherwise, sort their letters (`Vec<char>` then `.sort()`) and compare.

fn sont_anagrammes(a: &str, b: &str) -> bool {
    todo!()
}

fn main() {
    println!("{}", sont_anagrammes("chien", "niche"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oui() {
        assert!(sont_anagrammes("chien", "niche"));
        assert!(sont_anagrammes("Marie", "aimer"));
        assert!(sont_anagrammes("la crise", "le crisa"));
    }

    #[test]
    fn non() {
        assert!(!sont_anagrammes("chien", "chat"));
        assert!(!sont_anagrammes("aab", "abb"));
        assert!(!sont_anagrammes("rust", "Rust"));
    }
}
