// ⏱️ Challenge: Transposed matrix
//
// ## Task
// Write `transpose_matrix(m)`, which returns the transpose of matrix `m`:
// row 1 becomes column 1, row 2 becomes column 2, and so on.
// - All the rows have the same length.
// - An empty matrix gives an empty matrix.
//
// ## Examples
// ```
// [[1, 2, 3],        [[1, 4],
//  [4, 5, 6]]   →     [2, 5],
//                     [3, 6]]
//
// [[7]]  →  [[7]]
// []     →  []
// ```
//
// ## Hint
// The element at row `i`, column `j` goes to row `j`, column `i`.
// The result has `m[0].len()` rows; row `j` is built with
// `m.iter().map(|line| line[j]).collect()`.

fn transpose_matrix(m: &[Vec<i32>]) -> Vec<Vec<i32>> {
    todo!()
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
