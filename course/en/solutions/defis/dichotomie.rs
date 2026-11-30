fn look_up(v: &[i32], target: i32) -> Option<usize> {
    let (mut lo, mut hi) = (0, v.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match v[mid].cmp(&target) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
        }
    }
    None
}

fn main() {
    println!("{:?}", look_up(&[1, 3, 5, 7, 9], 7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn found() {
        let v = [1, 3, 5, 7, 9, 11];
        for (i, x) in v.iter().enumerate() {
            assert_eq!(look_up(&v, *x), Some(i));
        }
    }

    #[test]
    fn not_found() {
        assert_eq!(look_up(&[1, 3, 5], 4), None);
        assert_eq!(look_up(&[1, 3, 5], 0), None);
        assert_eq!(look_up(&[1, 3, 5], 9), None);
        assert_eq!(look_up(&[], 1), None);
    }
}
