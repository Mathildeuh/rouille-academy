// 🦀 generiques2 — Structs génériques (solution)

#[derive(Debug, PartialEq)]
struct Paire<T> {
    a: T,
    b: T,
}

impl<T> Paire<T> {
    fn nouvelle(a: T, b: T) -> Self {
        Paire { a, b }
    }

    fn echanger(self) -> Self {
        Paire { a: self.b, b: self.a }
    }
}

impl<T: PartialOrd> Paire<T> {
    fn plus_grand(&self) -> &T {
        if self.a >= self.b { &self.a } else { &self.b }
    }
}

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
