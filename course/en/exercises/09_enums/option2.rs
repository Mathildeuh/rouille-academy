// 🦀 option2 — Using an Option
//
// To read an Option, several tools:
//   - `match opt { Some(x) => ..., None => ... }`
//   - `if let Some(x) = opt { ... }`
//   - `opt.unwrap_or(default)`, `opt.map(|x| ...)`
//
// `nom_affiche` (displayed name) returns the username if there is one, otherwise "anonyme".
// `longueur_pseudo` returns the length of the username, or 0.
// Don't use unwrap()!

fn nom_affiche(pseudo: Option<&str>) -> String {
    pseudo.to_string()
}

fn longueur_pseudo(pseudo: Option<&str>) -> usize {
    pseudo.len()
}

fn main() {
    println!("{}", nom_affiche(None));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noms() {
        assert_eq!(nom_affiche(Some("ferris")), "ferris");
        assert_eq!(nom_affiche(None), "anonyme");
    }

    #[test]
    fn longueurs() {
        assert_eq!(longueur_pseudo(Some("abc")), 3);
        assert_eq!(longueur_pseudo(None), 0);
    }
}
