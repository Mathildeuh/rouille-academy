// 🦀 vec2 — Manipuler un vecteur
//
// Méthodes utiles : `sort()`, `dedup()` (retire les doublons CONSÉCUTIFS),
// `retain(|x| condition)` (garde ce qui respecte la condition),
// `contains(&x)`, `iter().max()`…
//
// `nettoyer` reçoit des scores et doit :
//   1. retirer les scores négatifs (invalides),
//   2. trier du plus petit au plus grand,
//   3. supprimer les doublons.

fn nettoyer(mut scores: Vec<i32>) -> Vec<i32> {
    // TODO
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
