// Bug du jour : Bonjour
//
// `salut` renvoie « Bonjour, » suivi du nom.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

fn salut(nom: &str) -> String {
    "Bonjour, " + nom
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
