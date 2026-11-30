// 🦀 iter2 — sum, fold et Option
//
// `moyenne` calcule la moyenne des notes ; elle renvoie None si la liste
// est vide (diviser par zéro, c'est non !).
// Deux soucis : Rust ne sait pas quel type `sum()` doit produire,
// et le cas de la liste vide n'est pas traité.

fn moyenne(notes: &[f64]) -> Option<f64> {
    let total = notes.iter().sum();
    Some(total / notes.len() as f64)
}

fn main() {
    println!("{:?}", moyenne(&[12.0, 15.0, 18.0]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moyennes() {
        assert_eq!(moyenne(&[12.0, 15.0, 18.0]), Some(15.0));
        assert_eq!(moyenne(&[7.5]), Some(7.5));
    }

    #[test]
    fn vide() {
        assert_eq!(moyenne(&[]), None);
    }
}
