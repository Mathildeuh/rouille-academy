// Bug du jour : L'initiale (solution)

fn initiale(nom: &str) -> char {
    nom.chars().next().unwrap()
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
