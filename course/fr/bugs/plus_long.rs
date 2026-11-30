// Bug du jour : Le plus long
//
// `plus_long` renvoie le plus long des deux textes (le premier en cas d'égalité).
// Ce code ne compile pas. Répare-le sans toucher aux tests.

fn plus_long(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", plus_long("rouille", "fer"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(plus_long("rouille", "fer"), "rouille");
        assert_eq!(plus_long("a", "bc"), "bc");
    }
}
