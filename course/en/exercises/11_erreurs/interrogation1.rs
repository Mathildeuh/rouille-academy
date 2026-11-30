// 🦀 interrogation1 — The ? operator
//
// `?` after a Result: if it's Ok(v), gives v; if it's Err(e),
// returns Err(e) from the function right away.
// It's the idiomatic way to pass errors up, without unwrap().
//
// `additionner_textes` adds two numbers written as text.
// Use `?` on each `parse()`.

use std::num::ParseIntError;

fn additionner_textes(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse();
    let y: i32 = b.parse();
    Ok(x + y)
}

fn main() {
    println!("{:?}", additionner_textes("2", "40"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn additions() {
        assert_eq!(additionner_textes("2", "40"), Ok(42));
        assert_eq!(additionner_textes("-1", "1"), Ok(0));
    }

    #[test]
    fn erreurs() {
        assert!(additionner_textes("deux", "40").is_err());
        assert!(additionner_textes("2", "").is_err());
    }
}
