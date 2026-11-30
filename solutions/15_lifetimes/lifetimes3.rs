// 🦀 lifetimes3 — Ne pas renvoyer une référence vers du local (solution)

fn salutation(nom: &str) -> String {
    format!("Bonjour, {nom} !")
}

fn main() {
    println!("{}", salutation("Ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn salue() {
        assert_eq!(salutation("Ferris"), "Bonjour, Ferris !");
    }
}
