// 🦀 erreurs_perso1 — Tes propres types d'erreur
//
// Un bon type d'erreur :
//   - est un enum qui liste les cas d'échec,
//   - implémente `std::fmt::Display` (message pour l'utilisateur),
//   - implémente `From<AutreErreur>` pour que `?` convertisse tout seul.
//
// `lire_temperature("21.5C")` doit renvoyer Ok(21.5).
// Erreurs possibles :
//   - pas de suffixe "C"  → TempErreur::Unite
//   - nombre invalide      → TempErreur::Nombre (via From<ParseFloatError>)
//
// Complète l'impl de Display et l'impl de From, puis utilise `?`.

use std::fmt;
use std::num::ParseFloatError;

#[derive(Debug, PartialEq)]
enum TempErreur {
    Unite,
    Nombre(ParseFloatError),
}

impl fmt::Display for TempErreur {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO : "unité manquante (attendu : C)" pour Unite,
        //        "nombre invalide" pour Nombre
        todo!()
    }
}

// TODO : impl From<ParseFloatError> for TempErreur { ... }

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
