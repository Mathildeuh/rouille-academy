// ⏱️ Défi : Les mots les plus fréquents
//
// ## Énoncé
// Écris `top_mots(texte, n)`, qui renvoie les `n` mots les plus fréquents du
// texte, avec leur nombre d'apparitions : `Vec<(mot, nombre)>`.
// - Les mots sont séparés par des espaces et comptés en minuscules.
// - Enlève la ponctuation `.` `,` `!` `?` collée aux mots.
// - Du plus fréquent au moins fréquent ; à égalité, par ordre alphabétique.
// - S'il y a moins de `n` mots différents, renvoie-les tous. Texte vide : `[]`.
//
// ## Exemples
// ```
// top_mots("Le chat et le chien, et LE poisson !", 2)
//   → [("le", 3), ("et", 2)]
// top_mots("b a c b a c d", 3)
//   → [("a", 2), ("b", 2), ("c", 2)]
// ```
//
// ## Piste
// Compte avec un `HashMap<String, usize>` (`*compte.entry(mot).or_insert(0) += 1`).
// Mets le résultat dans un `Vec`, trie avec `sort_by` : nombre décroissant
// (`b.1.cmp(&a.1)`), puis mot croissant (`.then(a.0.cmp(&b.0))`). Garde `n` éléments.

fn top_mots(texte: &str, n: usize) -> Vec<(String, usize)> {
    todo!()
}

fn main() {
    println!("{:?}", top_mots("le chat et le chien et le poisson", 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top() {
        assert_eq!(
            top_mots("Le chat et le chien, et LE poisson !", 2),
            vec![("le".to_string(), 3), ("et".to_string(), 2)]
        );
    }

    #[test]
    fn egalites_alphabetiques() {
        assert_eq!(
            top_mots("b a c b a c d", 3),
            vec![("a".to_string(), 2), ("b".to_string(), 2), ("c".to_string(), 2)]
        );
        assert!(top_mots("", 3).is_empty());
    }
}
