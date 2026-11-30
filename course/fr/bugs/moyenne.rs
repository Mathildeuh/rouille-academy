// Bug du jour : La moyenne
//
// `moyenne` renvoie la moyenne des notes, avec ses décimales.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

fn moyenne(notes: &[u32]) -> f64 {
    let total: u32 = notes.iter().sum();
    total / notes.len()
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
