// Bug du jour : Déjà parti
//
// `les_deux` renvoie le nom tel quel et sa version en majuscules.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

fn crier(s: String) -> String {
    s.to_uppercase()
}

fn les_deux(nom: String) -> (String, String) {
    let fort = crier(nom);
    (nom, fort)
}

fn main() {
    println!("{:?}", les_deux(String::from("ferris")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(les_deux(String::from("rust")), (String::from("rust"), String::from("RUST")));
    }
}
