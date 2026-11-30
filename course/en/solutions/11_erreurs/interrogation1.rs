// 🦀 interrogation1 — The ? operator (solution)

use std::num::ParseIntError;

fn add_texts(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    Ok(x + y)
}

fn main() {
    println!("{:?}", add_texts("2", "40"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn additions() {
        assert_eq!(add_texts("2", "40"), Ok(42));
        assert_eq!(add_texts("-1", "1"), Ok(0));
    }

    #[test]
    fn errors() {
        assert!(add_texts("two", "40").is_err());
        assert!(add_texts("2", "").is_err());
    }
}
