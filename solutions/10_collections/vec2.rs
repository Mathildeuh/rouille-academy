// 🦀 vec2 — Manipuler un vecteur (solution)

fn nettoyer(mut scores: Vec<i32>) -> Vec<i32> {
    scores.retain(|&s| s >= 0);
    scores.sort();
    scores.dedup();
    scores
}

fn main() {
    println!("{:?}", nettoyer(vec![5, -1, 3, 5, 3, 10]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nettoie() {
        assert_eq!(nettoyer(vec![5, -1, 3, 5, 3, 10]), vec![3, 5, 10]);
        assert_eq!(nettoyer(vec![-3, -2]), Vec::<i32>::new());
        assert_eq!(nettoyer(vec![0, 0, 0]), vec![0]);
    }
}
