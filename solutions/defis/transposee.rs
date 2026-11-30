fn transposer(m: &[Vec<i32>]) -> Vec<Vec<i32>> {
    let Some(premiere) = m.first() else { return vec![] };
    (0..premiere.len()).map(|c| m.iter().map(|ligne| ligne[c]).collect()).collect()
}

fn main() {
    println!("{:?}", transposer(&[vec![1, 2, 3], vec![4, 5, 6]]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transpose() {
        assert_eq!(transposer(&[vec![1, 2, 3], vec![4, 5, 6]]), vec![vec![1, 4], vec![2, 5], vec![3, 6]]);
        assert_eq!(transposer(&[vec![7]]), vec![vec![7]]);
        assert_eq!(transposer(&[]), Vec::<Vec<i32>>::new());
    }
}
