// 🦀 erreurs_perso1 — Your own error types
//
// A good error type:
//   - is an enum that lists the failure cases,
//   - implements `std::fmt::Display` (message for the user),
//   - implements `From<OtherError>` so `?` converts on its own.
//
// `lire_temperature("21.5C")` must return Ok(21.5).
// Possible errors:
//   - no "C" suffix      → TempErreur::Unite
//   - invalid number      → TempErreur::Nombre (via From<ParseFloatError>)
//
// Complete the Display impl and the From impl, then use `?`.

use std::fmt;
use std::num::ParseFloatError;

#[derive(Debug, PartialEq)]
enum TempErreur {
    Unite,
    Nombre(ParseFloatError),
}

impl fmt::Display for TempErreur {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO: "unité manquante (attendu : C)" for Unite,
        //       "nombre invalide" for Nombre (the tests expect these French messages)
        todo!()
    }
}

// TODO: impl From<ParseFloatError> for TempErreur { ... }

fn lire_temperature(s: &str) -> Result<f64, TempErreur> {
    let nombre = s.strip_suffix('C').ok_or(TempErreur::Unite)?;
    let valeur: f64 = nombre.trim().parse()?;
    Ok(valeur)
}

fn main() {
    match lire_temperature("21.5C") {
        Ok(t) => println!("{t} °C"),
        Err(e) => println!("Erreur : {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valide() {
        assert_eq!(lire_temperature("21.5C"), Ok(21.5));
        assert_eq!(lire_temperature("-3 C"), Ok(-3.0));
    }

    #[test]
    fn erreurs() {
        assert_eq!(lire_temperature("21.5"), Err(TempErreur::Unite));
        assert!(matches!(lire_temperature("chaudC"), Err(TempErreur::Nombre(_))));
    }

    #[test]
    fn messages() {
        assert_eq!(TempErreur::Unite.to_string(), "unité manquante (attendu : C)");
        let e = lire_temperature("xC").unwrap_err();
        assert_eq!(e.to_string(), "nombre invalide");
    }
}
