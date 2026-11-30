// 🦀 tests3 — Tests that return Result (solution)

fn parse_coords(s: &str) -> Result<(i32, i32), String> {
    let (x, y) = s.split_once(',').ok_or("missing comma")?;
    let x = x.trim().parse::<i32>().map_err(|e| e.to_string())?;
    let y = y.trim().parse::<i32>().map_err(|e| e.to_string())?;
    Ok((x, y))
}

fn main() {
    println!("{:?}", parse_coords("3, -4"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coords() -> Result<(), String> {
        let (x, y) = parse_coords("3, -4")?;
        assert_eq!((x, y), (3, -4));
        assert!(parse_coords("34").is_err());
        Ok(())
    }
}
