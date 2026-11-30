// 🦀 tests3 — Tests that return Result
//
// A test can return `Result<(), E>`: it fails if it returns Err.
// Upside: you can use `?` in the test instead of unwrap().
//
// The test below uses `?`, but doesn't return a Result…
// Fix its signature and end it with `Ok(())`.

fn parse_coordonnees(s: &str) -> Result<(i32, i32), String> {
    let (x, y) = s.split_once(',').ok_or("virgule manquante")?;
    let x = x.trim().parse::<i32>().map_err(|e| e.to_string())?;
    let y = y.trim().parse::<i32>().map_err(|e| e.to_string())?;
    Ok((x, y))
}

fn main() {
    println!("{:?}", parse_coordonnees("3, -4"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordonnees() {
        let (x, y) = parse_coordonnees("3, -4")?;
        assert_eq!((x, y), (3, -4));
        assert!(parse_coordonnees("34").is_err());
    }
}
