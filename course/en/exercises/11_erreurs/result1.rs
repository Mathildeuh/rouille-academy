// 🦀 result1 — Result<T, E>
//
// For an operation that can fail, you return `Result<T, E>`:
//   - `Ok(value)` on success
//   - `Err(error)` on failure
//
// `validate_age` returns the age if it's valid, or an error:
//   - `AgeError::Negative` if the age is < 0
//   - `AgeError::TooOld` if it's > 150

#[derive(Debug, PartialEq)]
enum AgeError {
    Negative,
    TooOld,
}

fn validate_age(age: i32) -> Result<u32, AgeError> {
    age as u32
}

fn main() {
    println!("{:?}", validate_age(30));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_inputs() {
        assert_eq!(validate_age(0), Ok(0));
        assert_eq!(validate_age(42), Ok(42));
        assert_eq!(validate_age(150), Ok(150));
    }

    #[test]
    fn invalid_inputs() {
        assert_eq!(validate_age(-1), Err(AgeError::Negative));
        assert_eq!(validate_age(151), Err(AgeError::TooOld));
    }
}
