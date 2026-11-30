// 🦀 move2 — Rendre la propriété (solution)

fn ajouter_fruit(mut fruits: Vec<String>, fruit: &str) -> Vec<String> {
    fruits.push(fruit.to_string());
    fruits
}

fn panier() -> Vec<String> {
    let fruits = Vec::new();
    let fruits = ajouter_fruit(fruits, "pomme");
    let fruits = ajouter_fruit(fruits, "kiwi");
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
