// 🦀 result1 — Result<T, E>
//
// For an operation that can fail, you return `Result<T, E>`:
//   - `Ok(value)` on success
//   - `Err(error)` on failure
//
// `valider_age` returns the age if it's valid, or an error:
//   - `AgeErreur::Negatif` if the age is < 0
//   - `AgeErreur::TropVieux` if it's > 150

#[derive(Debug, PartialEq)]
enum AgeErreur {
    Negatif,
    TropVieux,
}

fn valider_age(age: i32) -> Result<u32, AgeErreur> {
    age as u32
}

fn main() {
    println!("{:?}", valider_age(30));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valides() {
        assert_eq!(valider_age(0), Ok(0));
        assert_eq!(valider_age(42), Ok(42));
        assert_eq!(valider_age(150), Ok(150));
    }

    #[test]
    fn invalides() {
        assert_eq!(valider_age(-1), Err(AgeErreur::Negatif));
        assert_eq!(valider_age(151), Err(AgeErreur::TropVieux));
    }
}
