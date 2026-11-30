fn cesar(texte: &str, decalage: u8) -> String {
    texte
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() {
                ((c as u8 - b'a' + decalage % 26) % 26 + b'a') as char
            } else if c.is_ascii_uppercase() {
                ((c as u8 - b'A' + decalage % 26) % 26 + b'A') as char
            } else {
                c
            }
        })
        .collect()
}

fn main() {
    println!("{}", cesar("Bonjour, Ferris !", 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chiffre() {
        assert_eq!(cesar("abc", 1), "bcd");
        assert_eq!(cesar("xyz", 3), "abc");
        assert_eq!(cesar("Bonjour, Ferris !", 3), "Erqmrxu, Ihuulv !");
    }

    #[test]
    fn aller_retour() {
        assert_eq!(cesar(&cesar("Rust 2024", 7), 19), "Rust 2024");
    }
}
