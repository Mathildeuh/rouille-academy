// 🦀 iter1 — map, filter, collect (solution)

fn squares_of_evens(v: &[i32]) -> Vec<i32> {
    v.iter().filter(|&&x| x % 2 == 0).map(|x| x * x).collect()
}

fn main() {
    println!("{:?}", squares_of_evens(&[1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares() {
        assert_eq!(squares_of_evens(&[1, 2, 3, 4]), vec![4, 16]);
        assert_eq!(squares_of_evens(&[-2, 5]), vec![4]);
        assert!(squares_of_evens(&[1, 3]).is_empty());
    }
}
