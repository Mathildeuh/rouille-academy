// 🦀 hashmap1 — HashMap<K, V> (solution)

use std::collections::HashMap;

fn compter_mots(texte: &str) -> HashMap<String, u32> {
    let mut compte = HashMap::new();
    for mot in texte.split_whitespace() {
        *compte.entry(mot.to_lowercase()).or_insert(0) += 1;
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
