// 🦀 generiques2 — Generic structs
//
// A struct can be generic too: `struct Boite<T> { contenu: T }`.
// The impl block must then declare T: `impl<T> Boite<T> { ... }`.
// You can even add methods only for some T:
//     impl Paire<f64> { ... }   or   impl<T: Display> Paire<T> { ... }
//
// Complete `Paire<T>` (pair):
//   - `nouvelle(a, b)`   : constructor
//   - `echanger(self)`   : returns a Paire with a and b swapped
//   - `plus_grand(&self) -> &T` : only if T: PartialOrd

#[derive(Debug, PartialEq)]
struct Paire<T> {
    a: T,
    b: T,
}

// TODO: impl<T> Paire<T> { nouvelle, echanger }
// TODO: impl<T: PartialOrd> Paire<T> { plus_grand }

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
