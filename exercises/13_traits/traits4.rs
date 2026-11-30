// 🦀 traits4 — Objets trait : dyn Trait
//
// Pour stocker des valeurs de types DIFFÉRENTS qui partagent un trait dans
// une même collection, on utilise des « objets trait » : `Box<dyn Trait>`.
// L'appel de méthode est alors résolu à l'exécution.
//
// 1. Le vecteur `formes` doit contenir un Carre ET un Cercle :
//    corrige son type en `Vec<Box<dyn Forme>>`.
// 2. Complète `aire_totale`.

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
        3.0 * self.0 * self.0 // approximation de π pour simplifier !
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
