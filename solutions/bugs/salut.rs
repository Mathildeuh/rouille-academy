// Bug du jour : Bonjour (solution)

fn salut(nom: &str) -> String {
    format!("Bonjour, {nom}")
}

fn main() {
    println!("{}", salut("Ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(salut("Ferris"), "Bonjour, Ferris");
    }
}
