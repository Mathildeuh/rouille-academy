// Bug du jour : Le point d'interrogation (solution)

fn addition(a: &str, b: &str) -> Result<i32, std::num::ParseIntError> {
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    Ok(x + y)
}

fn main() {
    println!("{:?}", addition("2", "3"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(addition("2", "3"), Ok(5));
        assert!(addition("x", "1").is_err());
    }
}
