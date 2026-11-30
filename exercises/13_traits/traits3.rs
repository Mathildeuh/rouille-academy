// 🦀 traits3 — Display, le trait d'affichage
//
// Pour pouvoir écrire `println!("{}", x)` ou `x.to_string()`, le type de x
// doit implémenter `std::fmt::Display`.
// (Pour `{:?}`, c'est le trait `Debug`, qu'on peut dériver.)
//
// Implémente Display pour `Heure` : format "HH:MM" avec des zéros,
// par exemple Heure { h: 9, m: 5 } → "09:05".
// Indice : write!(f, "{:02}:{:02}", ...)

use std::fmt;

struct Heure {
    h: u8,
    m: u8,
}

// TODO : impl fmt::Display for Heure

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
