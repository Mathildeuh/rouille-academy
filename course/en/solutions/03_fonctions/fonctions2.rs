// 🦀 fonctions2 — Return value (solution)

fn is_even(n: i32) -> bool {
    n % 2 == 0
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
