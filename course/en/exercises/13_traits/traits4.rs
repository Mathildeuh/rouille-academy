// 🦀 traits4 — Trait objects: dyn Trait
//
// To store values of DIFFERENT types that share a trait in
// one collection, you use "trait objects": `Box<dyn Trait>`.
// The method call is then resolved at runtime.
//
// 1. The `formes` (shapes) vector must hold a Carre (square) AND a Cercle (circle):
//    change its type to `Vec<Box<dyn Forme>>`.
// 2. Complete `aire_totale` (total area).

trait Forme {
    fn aire(&self) -> f64;
}

struct Carre(f64);
struct Cercle(f64);

impl Forme for Carre {
    fn aire(&self) -> f64 {
        self.0 * self.0
    }
}

impl Forme for Cercle {
    fn aire(&self) -> f64 {
        3.0 * self.0 * self.0 // an approximation of π to keep it simple!
    }
}

fn formes() -> Vec<Carre> {
    vec![Box::new(Carre(2.0)), Box::new(Cercle(1.0))]
}

fn aire_totale(formes: &[Box<dyn Forme>]) -> f64 {
    todo!()
}

fn main() {
    println!("{}", aire_totale(&formes()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total() {
        assert_eq!(aire_totale(&formes()), 7.0);
        assert_eq!(aire_totale(&[]), 0.0);
    }
}
