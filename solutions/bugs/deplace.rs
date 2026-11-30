// Bug du jour : Déjà parti (solution)

fn crier(s: String) -> String {
    s.to_uppercase()
}

fn les_deux(nom: String) -> (String, String) {
    let fort = crier(nom.clone());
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
