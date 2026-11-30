// 🦀 iter2 — sum, fold et Option (solution)

fn moyenne(notes: &[f64]) -> Option<f64> {
    if notes.is_empty() {
        return None;
    }
    let total: f64 = notes.iter().sum();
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
