use std::collections::HashMap;

fn top_mots(texte: &str, n: usize) -> Vec<(String, usize)> {
    let mut compte: HashMap<String, usize> = HashMap::new();
    for mot in texte.split_whitespace() {
        let mot: String = mot.chars().filter(|c| !".,!?".contains(*c)).collect::<String>().to_lowercase();
        if !mot.is_empty() {
            *compte.entry(mot).or_insert(0) += 1;
        }
    }
    let mut v: Vec<(String, usize)> = compte.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.truncate(n);
    v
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
