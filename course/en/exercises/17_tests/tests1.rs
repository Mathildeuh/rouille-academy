// 🦀 tests1 — Writing a test
//
// A test is a function marked `#[test]`. It fails if it panics,
// for example when an assertion is false:
//   - assert!(condition)
//   - assert_eq!(left, right)   /   assert_ne!(left, right)
//
// The `is_adult` function is correct. But the tests are incomplete!
// Complete the three assertions to check that:
//   - 18 years → adult
//   - 17 years → not adult
//   - 40 years → adult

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
        assert!();
        assert!();
        assert_eq!();
    }
}
