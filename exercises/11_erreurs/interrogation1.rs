// 🦀 interrogation1 — L'opérateur ?
//
// `?` après un Result : si c'est Ok(v), donne v ; si c'est Err(e),
// renvoie immédiatement Err(e) depuis la fonction.
// C'est la façon idiomatique de propager les erreurs, sans unwrap().
//
// `additionner_textes` additionne deux nombres écrits en texte.
// Utilise `?` sur chaque `parse()`.

use std::num::ParseIntError;

fn additionner_textes(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse();
    let y: i32 = b.parse();
    Ok(x + y)
}

fn main() {
    println!("{:?}", additionner_textes("2", "40"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn additions() {
        assert_eq!(additionner_textes("2", "40"), Ok(42));
        assert_eq!(additionner_textes("-1", "1"), Ok(0));
    }

    #[test]
    fn erreurs() {
        assert!(additionner_textes("deux", "40").is_err());
        assert!(additionner_textes("2", "").is_err());
    }
}
