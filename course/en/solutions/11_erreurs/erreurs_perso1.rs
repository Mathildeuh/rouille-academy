// 🦀 erreurs_perso1 — Your own error types (solution)

use std::fmt;
use std::num::ParseFloatError;

#[derive(Debug, PartialEq)]
enum TempError {
    Unit,
    Number(ParseFloatError),
}

impl fmt::Display for TempError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TempError::Unit => write!(f, "missing unit (expected: C)"),
            TempError::Number(_) => write!(f, "invalid number"),
        }
    }
}

impl From<ParseFloatError> for TempError {
    fn from(e: ParseFloatError) -> Self {
        TempError::Number(e)
    }
}

fn read_temperature(s: &str) -> Result<f64, TempError> {
    let number = s.strip_suffix('C').ok_or(TempError::Unit)?;
    let value: f64 = number.trim().parse()?;
    Ok(value)
}

fn main() {
    match read_temperature("21.5C") {
        Ok(t) => println!("{t} °C"),
        Err(e) => println!("Error: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid() {
        assert_eq!(read_temperature("21.5C"), Ok(21.5));
        assert_eq!(read_temperature("-3 C"), Ok(-3.0));
    }

    #[test]
    fn errors() {
        assert_eq!(read_temperature("21.5"), Err(TempError::Unit));
        assert!(matches!(read_temperature("hotC"), Err(TempError::Number(_))));
    }

    #[test]
    fn messages() {
        assert_eq!(TempError::Unit.to_string(), "missing unit (expected: C)");
        let e = read_temperature("xC").unwrap_err();
        assert_eq!(e.to_string(), "invalid number");
    }
}
