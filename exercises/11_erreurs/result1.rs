// 🦀 result1 — Result<T, E>
//
// Pour une opération qui peut échouer, on renvoie `Result<T, E>` :
//   - `Ok(valeur)` en cas de succès
//   - `Err(erreur)` en cas d'échec
//
// `valider_age` renvoie l'âge s'il est valide, ou une erreur :
//   - `AgeErreur::Negatif` si l'âge est < 0
//   - `AgeErreur::TropVieux` s'il est > 150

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
