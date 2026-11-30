// 🦀 move2 — Giving ownership back
//
// A function that takes ownership of a value can also GIVE IT BACK
// by returning it. Here, `add_fruit` takes the vector, changes it…
// but forgets to give it back!
//
// Change the signature and the body of `add_fruit` so it
// returns the vector, then get it back in `basket`.

fn add_fruit(mut fruits: Vec<String>, fruit: &str) {
    fruits.push(fruit.to_string());
}

fn basket() -> Vec<String> {
    let fruits = Vec::new();
    add_fruit(fruits, "apple");
    add_fruit(fruits, "kiwi");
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
