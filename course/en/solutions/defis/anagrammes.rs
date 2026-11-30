fn are_anagrams(a: &str, b: &str) -> bool {
    let norm = |s: &str| -> Vec<char> {
        let mut v: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).flat_map(|c| c.to_lowercase()).collect();
        v.sort_unstable();
        v
    };
    a.to_lowercase() != b.to_lowercase() && norm(a) == norm(b)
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
