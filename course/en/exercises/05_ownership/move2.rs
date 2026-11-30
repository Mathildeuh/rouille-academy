// 🦀 move2 — Giving ownership back
//
// A function that takes ownership of a value can also GIVE IT BACK
// by returning it. Here, `ajouter_fruit` (add fruit) takes the vector, changes it…
// but forgets to give it back!
//
// Change the signature and the body of `ajouter_fruit` so it
// returns the vector, then get it back in `panier` (basket).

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
