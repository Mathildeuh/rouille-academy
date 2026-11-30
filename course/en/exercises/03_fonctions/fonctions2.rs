// 🦀 fonctions2 — Return value
//
// The last EXPRESSION of a function is its return value.
// Careful: adding a `;` turns the expression into a STATEMENT,
// which returns nothing (the "empty" type `()`).
// A single character is one too many here…

fn is_even(n: i32) -> bool {
    n % 2 == 0;
}

fn main() {
    println!("{}", is_even(4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evens_and_odds() {
        assert!(is_even(4));
        assert!(!is_even(7));
        assert!(is_even(0));
    }
}
