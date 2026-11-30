// 🦀 slices2 — Tranches de tableau (solution)

fn somme_milieu(v: &[i32]) -> i32 {
    if v.len() < 3 {
        return 0;
    }
    v[1..v.len() - 1].iter().sum()
}

fn main() {
    println!("{}", somme_milieu(&[1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn milieux() {
        assert_eq!(somme_milieu(&[1, 2, 3, 4]), 5);
        assert_eq!(somme_milieu(&vec![10, 1, 1, 1, 10]), 3);
        assert_eq!(somme_milieu(&[5, 5]), 0);
        assert_eq!(somme_milieu(&[]), 0);
    }
}
