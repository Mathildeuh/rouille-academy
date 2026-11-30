// 🦀 traits3 — Display (solution)

use std::fmt;

struct Heure {
    h: u8,
    m: u8,
}

impl fmt::Display for Heure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.h, self.m)
    }
}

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
