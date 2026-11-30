// 🦀 slices1 — Les tranches (slices)
//
// Une tranche `&s[debut..fin]` est une vue sur une partie d'une chaîne
// ou d'un tableau, SANS copie.
//
// `premier_mot` renvoie le premier mot d'une phrase (jusqu'au premier
// espace), ou la phrase entière s'il n'y a pas d'espace.
// Indice : `s.find(' ')` renvoie `Option<usize>` (la position de l'espace).

fn premier_mot(s: &str) -> &str {
    // TODO
    ""
}

fn main() {
    println!("{}", premier_mot("bonjour le monde"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premiers_mots() {
        assert_eq!(premier_mot("bonjour le monde"), "bonjour");
        assert_eq!(premier_mot("Rust"), "Rust");
        assert_eq!(premier_mot(""), "");
    }
}
