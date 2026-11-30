// 🦀 iter2 — sum, fold and Option
//
// `moyenne` computes the average of the grades; it returns None if the list
// is empty (no dividing by zero!).
// Two problems: Rust doesn't know which type `sum()` must produce,
// and the empty list case isn't handled.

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
