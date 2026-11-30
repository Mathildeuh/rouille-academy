fn chercher(v: &[i32], cible: i32) -> Option<usize> {
    let (mut bas, mut haut) = (0, v.len());
    while bas < haut {
        let milieu = bas + (haut - bas) / 2;
        match v[milieu].cmp(&cible) {
            std::cmp::Ordering::Equal => return Some(milieu),
            std::cmp::Ordering::Less => bas = milieu + 1,
            std::cmp::Ordering::Greater => haut = milieu,
        }
    }
    None
}

fn main() {
    println!("{:?}", chercher(&[1, 3, 5, 7, 9], 7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trouve() {
        let v = [1, 3, 5, 7, 9, 11];
        for (i, x) in v.iter().enumerate() {
            assert_eq!(chercher(&v, *x), Some(i));
        }
    }

    #[test]
    fn ne_trouve_pas() {
        assert_eq!(chercher(&[1, 3, 5], 4), None);
        assert_eq!(chercher(&[1, 3, 5], 0), None);
        assert_eq!(chercher(&[1, 3, 5], 9), None);
        assert_eq!(chercher(&[], 1), None);
    }
}
