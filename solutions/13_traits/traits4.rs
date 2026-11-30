// 🦀 traits4 — Objets trait (solution)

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
        3.0 * self.0 * self.0
    }
}

fn formes() -> Vec<Box<dyn Forme>> {
    vec![Box::new(Carre(2.0)), Box::new(Cercle(1.0))]
}

fn aire_totale(formes: &[Box<dyn Forme>]) -> f64 {
    formes.iter().map(|f| f.aire()).sum()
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
