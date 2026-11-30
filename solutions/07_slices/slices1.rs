// 🦀 slices1 — Les tranches (solution)

fn premier_mot(s: &str) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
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
