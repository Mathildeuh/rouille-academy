// Bug du jour : Référence perdue
//
// `le_plus_grand` renvoie une référence vers le plus grand nombre de la liste.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

fn le_plus_grand(v: &[i32]) -> &i32 {
    let max = *v.iter().max().unwrap();
    &max
}

fn main() {
    println!("{}", le_plus_grand(&[3, 9, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(*le_plus_grand(&[3, 9, 4]), 9);
        assert_eq!(*le_plus_grand(&[-1]), -1);
    }
}
