// 🦀 slices2 — Array slices
//
// `&[T]` is an array slice: it accepts a `&Vec<T>`,
// a `&[T; N]` or a part `&v[1..3]`.
//
// Write `somme_milieu` (middle sum): it returns the sum of the elements, ignoring
// the first and the last. For fewer than 3 elements, it returns 0.

fn somme_milieu(v: &[i32]) -> i32 {
    // TODO
    0
}

fn main() {
    println!("{}", somme_milieu(&[1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn milieux() {
        assert_eq!(somme_milieu(&[1, 2, 3, 4]), 5);
        assert_eq!(somme_milieu(&vec![10, 1, 1, 1, 10]), 3);
        assert_eq!(somme_milieu(&[5, 5]), 0);
        assert_eq!(somme_milieu(&[]), 0);
    }
}
