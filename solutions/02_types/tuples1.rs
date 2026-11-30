// 🦀 tuples1 — Les tuples (solution)

fn min_max(a: i32, b: i32, c: i32) -> (i32, i32) {
    let min = a.min(b).min(c);
    let max = a.max(b).max(c);
    (min, max)
}

fn main() {
    let (petit, grand) = min_max(3, 9, -2);
    println!("min = {petit}, max = {grand}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trouve_min_et_max() {
        assert_eq!(min_max(3, 9, -2), (-2, 9));
        assert_eq!(min_max(5, 5, 5), (5, 5));
    }
}
