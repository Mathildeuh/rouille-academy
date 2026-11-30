// 🦀 erreurs_perso1 — Tes propres types d'erreur (solution)

use std::fmt;
use std::num::ParseFloatError;

#[derive(Debug, PartialEq)]
enum TempErreur {
    Unite,
    Nombre(ParseFloatError),
}

impl fmt::Display for TempErreur {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TempErreur::Unite => write!(f, "unité manquante (attendu : C)"),
            TempErreur::Nombre(_) => write!(f, "nombre invalide"),
        }
    }
}

impl From<ParseFloatError> for TempErreur {
    fn from(e: ParseFloatError) -> Self {
        TempErreur::Nombre(e)
    }
}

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
