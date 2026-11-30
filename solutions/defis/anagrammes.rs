fn sont_anagrammes(a: &str, b: &str) -> bool {
    let norm = |s: &str| -> Vec<char> {
        let mut v: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).flat_map(|c| c.to_lowercase()).collect();
        v.sort_unstable();
        v
    };
    a.to_lowercase() != b.to_lowercase() && norm(a) == norm(b)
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
