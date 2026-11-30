// 🦀 iter2 — sum, fold and Option
//
// `average` computes the average of the grades; it returns None if the list
// is empty (no dividing by zero!).
// Two problems: Rust doesn't know which type `sum()` must produce,
// and the empty list case isn't handled.

fn average(notes: &[f64]) -> Option<f64> {
    let total = notes.iter().sum();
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
