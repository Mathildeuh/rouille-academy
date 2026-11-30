// 🦀 move1 — Le déplacement (move)
//
// Une `String` a UN SEUL propriétaire. Quand on la passe à une fonction
// qui prend `String`, on lui DONNE la chaîne : elle est « déplacée » (moved)
// et l'ancienne variable devient inutilisable.
//
// Fais compiler ce code SANS modifier `saluer` : la solution la plus simple
// ici est de cloner la chaîne pour le premier appel.

fn saluer(nom: String) -> String {
    format!("Salut {nom} !")
}

fn deux_saluts() -> (String, String) {
    let nom = String::from("Ferris");
    let a = saluer(nom);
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
