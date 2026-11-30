// 🦀 erreurs_perso1 — Your own error types
//
// A good error type:
//   - is an enum that lists the failure cases,
//   - implements `std::fmt::Display` (message for the user),
//   - implements `From<OtherError>` so `?` converts on its own.
//
// `read_temperature("21.5C")` must return Ok(21.5).
// Possible errors:
//   - no "C" suffix      → TempError::Unit
//   - invalid number      → TempError::Number (via From<ParseFloatError>)
//
// Complete the Display impl and the From impl, then use `?`.

use std::fmt;
use std::num::ParseFloatError;

#[derive(Debug, PartialEq)]
enum TempError {
    Unit,
    Number(ParseFloatError),
}

impl fmt::Display for TempError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO: "missing unit (expected: C)" for Unit,
        //       "invalid number" for Number
        todo!()
    }
}

// TODO: impl From<ParseFloatError> for TempError { ... }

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
