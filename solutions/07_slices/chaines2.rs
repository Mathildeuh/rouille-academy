// 🦀 chaines2 — Unicode et caractères (solution)

fn capitaliser(s: &str) -> String {
    let mut lettres = s.chars();
    match lettres.next() {
        None => String::new(),
        Some(premier) => premier.to_uppercase().collect::<String>() + lettres.as_str(),
    }
}

fn main() {
    println!("{}", capitaliser("ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitalise() {
        assert_eq!(capitaliser("ferris"), "Ferris");
        assert_eq!(capitaliser("élan"), "Élan");
        assert_eq!(capitaliser(""), "");
        assert_eq!(capitaliser("🦀 crabe"), "🦀 crabe");
    }
}
