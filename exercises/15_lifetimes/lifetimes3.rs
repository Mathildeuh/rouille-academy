// 🦀 lifetimes3 — Ne pas renvoyer une référence vers du local
//
// Cette fonction construit une String puis renvoie une référence dessus…
// mais la String est détruite à la fin de la fonction ! La référence
// pointerait dans le vide : Rust refuse (et c'est tant mieux).
//
// Ici, aucune lifetime ne peut sauver la situation : il faut renvoyer
// la valeur elle-même. Corrige la signature.

fn salutation(nom: &str) -> &str {
    let s = format!("Bonjour, {nom} !");
    &s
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
