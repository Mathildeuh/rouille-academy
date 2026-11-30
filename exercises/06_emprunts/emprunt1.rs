// 🦀 emprunt1 — Emprunter avec &
//
// Plutôt que de donner sa valeur (move), on peut la PRÊTER avec une
// référence `&`. La fonction peut la lire, puis le propriétaire la récupère.
//
// Modifie `longueur` pour qu'elle EMPRUNTE la chaîne au lieu de la prendre.
// N'utilise pas clone() : ce serait de la triche !

fn longueur(s: String) -> usize {
    s.chars().count()
}

fn mesurer() -> (usize, String) {
    let mot = String::from("rouille");
    let n = longueur(mot);
    (n, mot)
}

fn main() {
    println!("{:?}", mesurer());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesure_et_garde() {
        assert_eq!(mesurer(), (7, String::from("rouille")));
        assert_eq!(longueur(&String::from("été")), 3);
    }
}
