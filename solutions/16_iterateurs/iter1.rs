// 🦀 iter1 — map, filter, collect (solution)

fn carres_des_pairs(v: &[i32]) -> Vec<i32> {
    v.iter().filter(|&&x| x % 2 == 0).map(|x| x * x).collect()
}

fn main() {
    println!("{:?}", carres_des_pairs(&[1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carres() {
        assert_eq!(carres_des_pairs(&[1, 2, 3, 4]), vec![4, 16]);
        assert_eq!(carres_des_pairs(&[-2, 5]), vec![4]);
        assert!(carres_des_pairs(&[1, 3]).is_empty());
    }
}
