// 🦀 emprunt3 — The borrow checker's golden rule (solution)
//
// `numbers[0]` is an i32 (Copy): we can copy the value instead of
// keeping a reference. The read is then over before the push.

fn add_and_read_first() -> (i32, usize) {
    let mut numbers = vec![10, 20, 30];
    let first = numbers[0];
    numbers.push(40);
    (first, numbers.len())
}

fn main() {
    println!("{:?}", add_and_read_first());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_and_size() {
        assert_eq!(add_and_read_first(), (10, 4));
    }
}
