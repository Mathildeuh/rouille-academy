// 🦀 generiques3 — Generic traits and where
//
// When the bounds get long, a `where` clause makes the signature
// easier to read:
//     fn f<T, U>(t: T, u: U) where T: Display + Clone, U: Debug { ... }
//
// Write `summarize`: it takes a slice of printable elements and
// returns their representations separated by ", ", between square brackets.
// Example: summarize(&[1, 2, 3]) == "[1, 2, 3]"
// Use a `where T: std::fmt::Display` clause.

// TODO: fn summarize<T>(elements: &[T]) -> String where ...

fn main() {
    println!("{}", summarize(&["a", "b"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summaries() {
        assert_eq!(summarize(&[1, 2, 3]), "[1, 2, 3]");
        assert_eq!(summarize(&["rust"]), "[rust]");
        assert_eq!(summarize::<f64>(&[]), "[]");
    }
}
