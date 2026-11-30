// 🦀 result1 — Result<T, E> (solution)

#[derive(Debug, PartialEq)]
enum AgeError {
    Negative,
    TooOld,
}

fn validate_age(age: i32) -> Result<u32, AgeError> {
    if age < 0 {
        Err(AgeError::Negative)
    } else if age > 150 {
        Err(AgeError::TooOld)
    } else {
        Ok(age as u32)
    }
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
