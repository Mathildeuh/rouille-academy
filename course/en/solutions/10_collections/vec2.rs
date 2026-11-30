// 🦀 vec2 — Working with a vector (solution)

fn clean(mut scores: Vec<i32>) -> Vec<i32> {
    scores.retain(|&s| s >= 0);
    scores.sort();
    scores.dedup();
    scores
}

fn main() {
    println!("{:?}", clean(vec![5, -1, 3, 5, 3, 10]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans() {
        assert_eq!(clean(vec![5, -1, 3, 5, 3, 10]), vec![3, 5, 10]);
        assert_eq!(clean(vec![-3, -2]), Vec::<i32>::new());
        assert_eq!(clean(vec![0, 0, 0]), vec![0]);
    }
}
