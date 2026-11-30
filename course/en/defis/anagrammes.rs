// ⏱️ Challenge: Anagrams
//
// ## Task
// Write `are_anagrams(a, b)`, which says whether the two
// texts use exactly the same letters, each the same number of times.
// - Ignore capitals and spaces.
// - A word isn't an anagram of itself: `"rust"` and `"Rust"` → `false`.
//
// ## Examples
// ```
// are_anagrams("listen", "silent") → true
// are_anagrams("Elbow", "below")   → true
// are_anagrams("aab", "abb")       → false (not as many a's and b's)
// are_anagrams("rust", "Rust")     → false (it's the same word)
// ```
//
// ## Hint
// Put each text in lowercase without spaces. If they're equal, it's the
// same word. Otherwise, sort their letters (`Vec<char>` then `.sort()`) and compare.

fn are_anagrams(a: &str, b: &str) -> bool {
    todo!()
}

fn main() {
    println!("{}", are_anagrams("night", "thing"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yes() {
        assert!(are_anagrams("night", "thing"));
        assert!(are_anagrams("Listen", "silent"));
        assert!(are_anagrams("dormitory", "dirty room"));
    }

    #[test]
    fn no() {
        assert!(!are_anagrams("night", "cat"));
        assert!(!are_anagrams("aab", "abb"));
        assert!(!are_anagrams("rust", "Rust"));
    }
}
