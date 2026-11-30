// 🦀 traits3 — Display, the printing trait
//
// To be able to write `println!("{}", x)` or `x.to_string()`, the type of x
// must implement `std::fmt::Display`.
// (For `{:?}`, it's the `Debug` trait, which you can derive.)
//
// Implement Display for `Heure` (time): "HH:MM" format with zeros,
// for example Heure { h: 9, m: 5 } → "09:05".
// Hint: write!(f, "{:02}:{:02}", ...)

use std::fmt;

struct Heure {
    h: u8,
    m: u8,
}

// TODO: impl fmt::Display for Heure

fn main() {
    println!("Il est {}", Heure { h: 9, m: 5 });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn affichage() {
        assert_eq!(Heure { h: 9, m: 5 }.to_string(), "09:05");
        assert_eq!(format!("{}", Heure { h: 23, m: 59 }), "23:59");
    }
}
