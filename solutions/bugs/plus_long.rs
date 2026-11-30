// Bug du jour : Le plus long (solution)

fn plus_long<'a>(a: &'a str, b: &'a str) -> &'a str {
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
