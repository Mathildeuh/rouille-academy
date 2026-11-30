// 🦀 generiques2 — Structs génériques
//
// Une struct peut aussi être générique : `struct Boite<T> { contenu: T }`.
// Le bloc impl doit alors déclarer T : `impl<T> Boite<T> { ... }`.
// On peut même ajouter des méthodes seulement pour certains T :
//     impl Paire<f64> { ... }   ou   impl<T: Display> Paire<T> { ... }
//
// Complète `Paire<T>` :
//   - `nouvelle(a, b)`   : constructeur
//   - `echanger(self)`   : renvoie une Paire avec a et b inversés
//   - `plus_grand(&self) -> &T` : uniquement si T: PartialOrd

#[derive(Debug, PartialEq)]
struct Paire<T> {
    a: T,
    b: T,
}

// TODO : impl<T> Paire<T> { nouvelle, echanger }
// TODO : impl<T: PartialOrd> Paire<T> { plus_grand }

fn main() {
    let p = Paire::nouvelle(1, 2);
    println!("{:?}", p.echanger());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echange() {
        assert_eq!(Paire::nouvelle(1, 2).echanger(), Paire { a: 2, b: 1 });
        assert_eq!(Paire::nouvelle("x", "y").echanger(), Paire { a: "y", b: "x" });
    }

    #[test]
    fn plus_grand() {
        assert_eq!(*Paire::nouvelle(3, 9).plus_grand(), 9);
        assert_eq!(*Paire::nouvelle("zèbre", "abeille").plus_grand(), "zèbre");
    }
}
