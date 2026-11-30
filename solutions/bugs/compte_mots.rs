// Bug du jour : Compter les mots (solution)

use std::collections::HashMap;

fn compte(texte: &str) -> HashMap<&str, u32> {
    let mut vus = HashMap::new();
    for mot in texte.split_whitespace() {
        *vus.entry(mot).or_insert(0) += 1;
    }
    vus
}

fn main() {
    println!("{:?}", compte("le crabe et le fer"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        let c = compte("le crabe et le fer");
        assert_eq!(c["le"], 2);
        assert_eq!(c["crabe"], 1);
        assert_eq!(c.len(), 4);
    }
}
