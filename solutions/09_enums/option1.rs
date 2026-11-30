// 🦀 option1 — Option (solution)

fn premier_pair(nombres: &[i32]) -> Option<i32> {
    for &n in nombres {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn main() {
    println!("{:?}", premier_pair(&[1, 3, 4, 6]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trouve() {
        assert_eq!(premier_pair(&[1, 3, 4, 6]), Some(4));
        assert_eq!(premier_pair(&[0]), Some(0));
    }

    #[test]
    fn ne_trouve_pas() {
        assert_eq!(premier_pair(&[1, 3, 5]), None);
        assert_eq!(premier_pair(&[]), None);
    }
}
