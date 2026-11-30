// 🦀 move2 — Giving ownership back (solution)

fn add_fruit(mut fruits: Vec<String>, fruit: &str) -> Vec<String> {
    fruits.push(fruit.to_string());
    fruits
}

fn basket() -> Vec<String> {
    let fruits = Vec::new();
    let fruits = add_fruit(fruits, "apple");
    let fruits = add_fruit(fruits, "kiwi");
    fruits
}

fn main() {
    println!("{:?}", basket());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_fruits() {
        assert_eq!(basket(), vec!["apple", "kiwi"]);
    }
}
