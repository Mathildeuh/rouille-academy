// 🦀 traits3 — Display, the printing trait
//
// To be able to write `println!("{}", x)` or `x.to_string()`, the type of x
// must implement `std::fmt::Display`.
// (For `{:?}`, it's the `Debug` trait, which you can derive.)
//
// Implement Display for `Time`: "HH:MM" format with zeros,
// for example Time { h: 9, m: 5 } → "09:05".
// Hint: write!(f, "{:02}:{:02}", ...)

use std::fmt;

struct Time {
    h: u8,
    m: u8,
}

// TODO: impl fmt::Display for Time

fn main() {
    println!("It is {}", Time { h: 9, m: 5 });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output() {
        assert_eq!(Time { h: 9, m: 5 }.to_string(), "09:05");
        assert_eq!(format!("{}", Time { h: 23, m: 59 }), "23:59");
    }
}
