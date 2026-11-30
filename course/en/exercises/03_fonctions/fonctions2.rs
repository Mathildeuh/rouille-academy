// 🦀 fonctions2 — Return value
//
// The last EXPRESSION of a function is its return value.
// Careful: adding a `;` turns the expression into a STATEMENT,
// which returns nothing (the "empty" type `()`).
// A single character is one too many here…

fn est_pair(n: i32) -> bool {
    n % 2 == 0;
}

fn main() {
    println!("{}", est_pair(4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_et_impairs() {
        assert!(est_pair(4));
        assert!(!est_pair(7));
        assert!(est_pair(0));
    }
}
