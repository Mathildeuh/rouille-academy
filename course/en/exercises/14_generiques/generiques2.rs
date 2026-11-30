// 🦀 generiques2 — Generic structs
//
// A struct can be generic too: `struct Boite<T> { contenu: T }`.
// The impl block must then declare T: `impl<T> Boite<T> { ... }`.
// You can even add methods only for some T:
//     impl Pair<f64> { ... }   or   impl<T: Display> Pair<T> { ... }
//
// Complete `Pair<T>`:
//   - `new(a, b)`   : constructor
//   - `swap(self)`   : returns a Pair with a and b swapped
//   - `largest(&self) -> &T` : only if T: PartialOrd

#[derive(Debug, PartialEq)]
struct Pair<T> {
    a: T,
    b: T,
}

// TODO: impl<T> Pair<T> { new, swap }
// TODO: impl<T: PartialOrd> Pair<T> { largest }

fn main() {
    let p = Pair::new(1, 2);
    println!("{:?}", p.swap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swaps() {
        assert_eq!(Pair::new(1, 2).swap(), Pair { a: 2, b: 1 });
        assert_eq!(Pair::new("x", "y").swap(), Pair { a: "y", b: "x" });
    }

    #[test]
    fn largest() {
        assert_eq!(*Pair::new(3, 9).largest(), 9);
        assert_eq!(*Pair::new("zebra", "bee").largest(), "zebra");
    }
}
