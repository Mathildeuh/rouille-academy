// Bug of the day: Three of the same card
//
// `three_times` returns a deck of three copies of the card.
// This code does not compile. Fix it without touching the tests.

#[derive(Debug)]
struct Card {
    name: String,
}

fn three_times(c: Card) -> Vec<Card> {
    let mut deck = Vec::new();
    for _ in 0..3 {
        deck.push(c);
    }
    deck
}

fn main() {
    println!("{:?}", three_times(Card { name: String::from("ace") }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        let p = three_times(Card { name: String::from("ace") });
        assert_eq!(p.len(), 3);
        assert_eq!(p[2].name, "ace");
    }
}
