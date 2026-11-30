// 🦀 chaines2 — Unicode and characters (solution)

fn capitalize(s: &str) -> String {
    let mut letters = s.chars();
    match letters.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + letters.as_str(),
    }
}

fn main() {
    println!("{}", capitalize("ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitalizes() {
        assert_eq!(capitalize("ferris"), "Ferris");
        assert_eq!(capitalize("élan"), "Élan");
        assert_eq!(capitalize(""), "");
        assert_eq!(capitalize("🦀 crab"), "🦀 crab");
    }
}
