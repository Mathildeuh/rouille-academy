// 🦀 tests3 — Des tests qui renvoient Result (solution)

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
    fn coordonnees() -> Result<(), String> {
        let (x, y) = parse_coordonnees("3, -4")?;
        assert_eq!((x, y), (3, -4));
        assert!(parse_coordonnees("34").is_err());
        Ok(())
    }
}
