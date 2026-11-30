// Bug du jour : Référence perdue (solution)

fn le_plus_grand(v: &[i32]) -> &i32 {
    v.iter().max().unwrap()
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
