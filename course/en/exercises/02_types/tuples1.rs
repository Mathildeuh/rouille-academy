// 🦀 tuples1 — Tuples
//
// A tuple groups several values, possibly of different types:
// (i32, f64, &str). You read the elements with .0, .1… or by destructuring:
//     let (a, b) = my_tuple;
//
// `min_max` must return the smallest AND the largest of the three numbers.
// But its signature only returns a single i32!

fn min_max(a: i32, b: i32, c: i32) -> i32 {
    let min = a.min(b).min(c);
    let max = a.max(b).max(c);
    (min, max)
}

fn main() {
    let (small, big) = min_max(3, 9, -2);
    println!("min = {small}, max = {big}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_min_and_max() {
        assert_eq!(min_max(3, 9, -2), (-2, 9));
        assert_eq!(min_max(5, 5, 5), (5, 5));
    }
}
