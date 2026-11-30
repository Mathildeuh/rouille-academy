// 🦀 option2 — Utiliser une Option
//
// Pour lire une Option, plusieurs outils :
//   - `match opt { Some(x) => ..., None => ... }`
//   - `if let Some(x) = opt { ... }`
//   - `opt.unwrap_or(defaut)`, `opt.map(|x| ...)`
//
// `nom_affiche` renvoie le pseudo s'il existe, sinon "anonyme".
// `longueur_pseudo` renvoie la longueur du pseudo, ou 0.
// N'utilise pas unwrap() !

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
