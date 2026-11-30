// ⏱️ Challenge: Binary search
//
// ## Task
// Write `look_up(v, target)`, which returns the position of
// `target` in the array `v`, already sorted from smallest to largest:
// - `Some(position)` if the target is there;
// - `None` otherwise (including for an empty array).
// Not allowed: `binary_search`, `position`, `contains` or going through the
// array cell by cell. You must cut the search area in half at each step.
//
// ## Examples
// ```
// look_up(&[1, 3, 5, 7, 9], 7) → Some(3)
// look_up(&[1, 3, 5], 4)       → None
// look_up(&[], 1)              → None
// ```
//
// ## Hint
// Keep two bounds `begin` and `fin` (start, end: the area `begin..fin`). Look
// at the middle element: too small, search right; too big, search left.
// With `fin` excluded, you avoid subtractions that go below zero (`usize`).

fn look_up(v: &[i32], target: i32) -> Option<usize> {
    todo!()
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
