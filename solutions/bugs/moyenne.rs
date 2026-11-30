// Bug du jour : La moyenne (solution)

fn moyenne(notes: &[u32]) -> f64 {
    let total: u32 = notes.iter().sum();
    total as f64 / notes.len() as f64
}

fn main() {
    println!("{}", moyenne(&[12, 15, 9]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(moyenne(&[10, 15, 20]), 15.0);
        assert_eq!(moyenne(&[1, 2]), 1.5);
    }
}
