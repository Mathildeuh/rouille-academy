// Bug of the day: Hello
//
// `greet` returns "Hello, " followed by the name.
// This code does not compile. Fix it without touching the tests.

fn greet(name: &str) -> String {
    "Hello, " + name
}

fn main() {
    println!("{}", greet("Ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(greet("Ferris"), "Hello, Ferris");
    }
}
