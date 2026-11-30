// 🦀 result1 — Result<T, E> (solution)

#[derive(Debug, PartialEq)]
enum AgeErreur {
    Negatif,
    TropVieux,
}

fn valider_age(age: i32) -> Result<u32, AgeErreur> {
    if age < 0 {
        Err(AgeErreur::Negatif)
    } else if age > 150 {
        Err(AgeErreur::TropVieux)
    } else {
        Ok(age as u32)
    }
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
