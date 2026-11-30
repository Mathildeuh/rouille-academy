// 🦀 tests3 — Des tests qui renvoient Result
//
// Un test peut renvoyer `Result<(), E>` : il échoue s'il renvoie Err.
// Avantage : on peut utiliser `?` dans le test au lieu de unwrap().
//
// Le test ci-dessous utilise `?`, mais ne renvoie pas de Result…
// Corrige sa signature et termine-le par `Ok(())`.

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
