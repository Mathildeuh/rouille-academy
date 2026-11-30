// 🦀 hashmap1 — HashMap<K, V>
//
// Une HashMap associe des clés à des valeurs.
// L'API « entry » est idéale pour compter :
//     *map.entry(cle).or_insert(0) += 1;
//
// `compter_mots` compte les occurrences de chaque mot (séparés par des
// espaces), en minuscules.

use std::collections::HashMap;

fn compter_mots(texte: &str) -> HashMap<String, u32> {
    let mut compte = HashMap::new();
    for mot in texte.split_whitespace() {
        // TODO
    }
    compte
}

fn main() {
    println!("{:?}", compter_mots("le chat et le chien"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compte() {
        let c = compter_mots("Le chat et le chien et LE poisson");
        assert_eq!(c["le"], 3);
        assert_eq!(c["et"], 2);
        assert_eq!(c["chat"], 1);
        assert_eq!(c.len(), 5);
    }

    #[test]
    fn vide() {
        assert!(compter_mots("").is_empty());
    }
}
