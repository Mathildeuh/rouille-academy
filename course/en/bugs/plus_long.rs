// Bug of the day: The longest
//
// `longest` returns the longer of the two strings (the first one on a tie).
// This code does not compile. Fix it without touching the tests.

fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("rusty", "iron"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(longest("rusty", "iron"), "rusty");
        assert_eq!(longest("a", "bc"), "bc");
    }
}
