// ⏱️ Défi : Les mots les plus fréquents
//
// Renvoie les `n` mots les plus fréquents du texte (en minuscules), du plus
// fréquent au moins fréquent ; à fréquence égale, par ordre alphabétique.
// Les mots sont séparés par des espaces ; ignore la ponctuation . , ! ?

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
