// Bug of the day: The question mark
//
// `add` reads two numbers written as text and returns their sum, or the parsing error.
// This code does not compile. Fix it without touching the tests.

fn add(a: &str, b: &str) -> i32 {
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    x + y
}

fn main() {
    println!("{:?}", add("2", "3"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(add("2", "3"), Ok(5));
        assert!(add("x", "1").is_err());
    }
}
