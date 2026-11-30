// 🦀 move1 — Le déplacement (solution)

fn saluer(nom: String) -> String {
    format!("Salut {nom} !")
}

fn deux_saluts() -> (String, String) {
    let nom = String::from("Ferris");
    let a = saluer(nom.clone());
    let b = saluer(nom);
    (a, b)
}

fn main() {
    println!("{:?}", deux_saluts());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deux_fois() {
        let (a, b) = deux_saluts();
        assert_eq!(a, "Salut Ferris !");
        assert_eq!(b, "Salut Ferris !");
    }
}
