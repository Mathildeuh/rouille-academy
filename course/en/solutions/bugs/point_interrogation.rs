// Bug of the day: The question mark (solution)

fn add(a: &str, b: &str) -> Result<i32, std::num::ParseIntError> {
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    Ok(x + y)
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
