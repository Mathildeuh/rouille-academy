// Bug du jour : L'initiale
//
// `initiale` renvoie la première lettre du nom (le nom n'est jamais vide).
// Ce code ne compile pas. Répare-le sans toucher aux tests.

fn initiale(nom: &str) -> char {
    nom[0]
}

fn main() {
    println!("{}", initiale("Ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(initiale("Ferris"), 'F');
        assert_eq!(initiale("Élodie"), 'É');
    }
}
