// 🦀 tests1 — Writing a test (solution)

fn is_adult(age: u32) -> bool {
    age >= 18
}

fn main() {
    println!("{}", is_adult(18));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adulthood() {
        assert!(is_adult(18));
        assert!(!is_adult(17));
        assert_eq!(is_adult(40), true);
    }
}
