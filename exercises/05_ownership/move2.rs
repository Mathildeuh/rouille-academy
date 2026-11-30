// 🦀 move2 — Rendre la propriété
//
// Une fonction qui prend possession d'une valeur peut aussi la RENDRE
// en la renvoyant. Ici, `ajouter_fruit` prend le vecteur, le modifie…
// mais oublie de le rendre !
//
// Change la signature et le corps de `ajouter_fruit` pour qu'elle
// renvoie le vecteur, puis récupère-le dans `panier`.

fn ajouter_fruit(mut fruits: Vec<String>, fruit: &str) {
    fruits.push(fruit.to_string());
}

fn panier() -> Vec<String> {
    let fruits = Vec::new();
    ajouter_fruit(fruits, "pomme");
    ajouter_fruit(fruits, "kiwi");
    fruits
}

fn main() {
    println!("{:?}", panier());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deux_fruits() {
        assert_eq!(panier(), vec!["pomme", "kiwi"]);
    }
}
