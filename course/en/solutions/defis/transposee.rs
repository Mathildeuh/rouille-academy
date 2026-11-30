fn transpose_matrix(m: &[Vec<i32>]) -> Vec<Vec<i32>> {
    let Some(first_row) = m.first() else { return vec![] };
    (0..first_row.len()).map(|c| m.iter().map(|line| line[c]).collect()).collect()
}

fn main() {
    println!("{:?}", transpose_matrix(&[vec![1, 2, 3], vec![4, 5, 6]]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transpose() {
        assert_eq!(transpose_matrix(&[vec![1, 2, 3], vec![4, 5, 6]]), vec![vec![1, 4], vec![2, 5], vec![3, 6]]);
        assert_eq!(transpose_matrix(&[vec![7]]), vec![vec![7]]);
        assert_eq!(transpose_matrix(&[]), Vec::<Vec<i32>>::new());
    }
}
