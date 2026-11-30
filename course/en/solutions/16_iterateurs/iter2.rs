// 🦀 iter2 — sum, fold and Option (solution)

fn average(notes: &[f64]) -> Option<f64> {
    if notes.is_empty() {
        return None;
    }
    let total: f64 = notes.iter().sum();
    Some(total / notes.len() as f64)
}

fn main() {
    println!("{:?}", average(&[12.0, 15.0, 18.0]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages() {
        assert_eq!(average(&[12.0, 15.0, 18.0]), Some(15.0));
        assert_eq!(average(&[7.5]), Some(7.5));
    }

    #[test]
    fn empty() {
        assert_eq!(average(&[]), None);
    }
}
