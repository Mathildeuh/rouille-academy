// 🦀 option2 — Utiliser une Option (solution)

fn nom_affiche(pseudo: Option<&str>) -> String {
    pseudo.unwrap_or("anonyme").to_string()
}

fn longueur_pseudo(pseudo: Option<&str>) -> usize {
    pseudo.map(|p| p.len()).unwrap_or(0)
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
