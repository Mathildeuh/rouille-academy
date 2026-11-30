// 🦀 enums2 — Variantes avec données (solution)

use std::f64::consts::PI;

enum Forme {
    Cercle(f64),
    Rectangle { largeur: f64, hauteur: f64 },
    Triangle { base: f64, hauteur: f64 },
}

fn aire(f: &Forme) -> f64 {
    match f {
        Forme::Cercle(r) => PI * r * r,
        Forme::Rectangle { largeur, hauteur } => largeur * hauteur,
        Forme::Triangle { base, hauteur } => base * hauteur / 2.0,
    }
}

fn main() {
    println!("{}", aire(&Forme::Cercle(1.0)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aires() {
        assert!((aire(&Forme::Cercle(1.0)) - PI).abs() < 1e-9);
        assert_eq!(aire(&Forme::Rectangle { largeur: 3.0, hauteur: 4.0 }), 12.0);
        assert_eq!(aire(&Forme::Triangle { base: 6.0, hauteur: 2.0 }), 6.0);
    }
}
