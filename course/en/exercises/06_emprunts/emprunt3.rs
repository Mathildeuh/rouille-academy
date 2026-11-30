// 🦀 emprunt3 — The borrow checker's golden rule
//
// At any given moment, you can have:
//   - EITHER as many `&` references (reading) as you like,
//   - OR ONE SINGLE `&mut` reference (writing).
// Never both at the same time.
//
// Here, `first` reads the vector while we try to modify it.
// Rearrange the code (without clone) so the reading is over
// before the modification: the returned value must stay the same.

fn add_and_read_first() -> (i32, usize) {
    let mut numbers = vec![10, 20, 30];
    let first = &numbers[0];
    numbers.push(40);
    (*first, numbers.len())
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
