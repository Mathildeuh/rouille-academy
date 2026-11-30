// 🦀 traits3 — Display, the printing trait (solution)

use std::fmt;

struct Time {
    h: u8,
    m: u8,
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.h, self.m)
    }
}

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
