// 🦀 slices2 — Array slices (solution)

fn sum_mid(v: &[i32]) -> i32 {
    if v.len() < 3 {
        return 0;
    }
    v[1..v.len() - 1].iter().sum()
}

fn main() {
    println!("{}", sum_mid(&[1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mids() {
        assert_eq!(sum_mid(&[1, 2, 3, 4]), 5);
        assert_eq!(sum_mid(&vec![10, 1, 1, 1, 10]), 3);
        assert_eq!(sum_mid(&[5, 5]), 0);
        assert_eq!(sum_mid(&[]), 0);
    }
}
