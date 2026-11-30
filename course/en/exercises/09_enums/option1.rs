// 🦀 option1 — Option: there's no null in Rust
//
// When a value may be missing, you use `Option<T>`:
//   - `Some(value)` if there is a value
//   - `None` otherwise
// You can't forget to handle the "empty" case: the compiler makes sure.
//
// `first_even` returns the first even number of the array, if there is one.
// The code returns a bare i32 while an Option<i32> is expected…

fn first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return n;
        }
    }
    0
}

fn main() {
    println!("{:?}", first_even(&[1, 3, 4, 6]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn found() {
        assert_eq!(first_even(&[1, 3, 4, 6]), Some(4));
        assert_eq!(first_even(&[0]), Some(0));
    }

    #[test]
    fn not_found() {
        assert_eq!(first_even(&[1, 3, 5]), None);
        assert_eq!(first_even(&[]), None);
    }
}
