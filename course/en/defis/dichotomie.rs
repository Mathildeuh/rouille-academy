// ⏱️ Challenge: Binary search
//
// ## Task
// Write `chercher(v, cible)` (search, target), which returns the position of
// `cible` in the array `v`, already sorted from smallest to largest:
// - `Some(position)` if the target is there;
// - `None` otherwise (including for an empty array).
// Not allowed: `binary_search`, `position`, `contains` or going through the
// array cell by cell. You must cut the search area in half at each step.
//
// ## Examples
// ```
// chercher(&[1, 3, 5, 7, 9], 7) → Some(3)
// chercher(&[1, 3, 5], 4)       → None
// chercher(&[], 1)              → None
// ```
//
// ## Hint
// Keep two bounds `debut` and `fin` (start, end: the area `debut..fin`). Look
// at the middle element: too small, search right; too big, search left.
// With `fin` excluded, you avoid subtractions that go below zero (`usize`).

fn chercher(v: &[i32], cible: i32) -> Option<usize> {
    todo!()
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
