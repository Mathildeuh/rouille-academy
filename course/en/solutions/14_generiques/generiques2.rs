// 🦀 generiques2 — Generic structs (solution)

#[derive(Debug, PartialEq)]
struct Pair<T> {
    a: T,
    b: T,
}

impl<T> Pair<T> {
    fn new(a: T, b: T) -> Self {
        Pair { a, b }
    }

    fn swap(self) -> Self {
        Pair { a: self.b, b: self.a }
    }
}

impl<T: PartialOrd> Pair<T> {
    fn largest(&self) -> &T {
        if self.a >= self.b { &self.a } else { &self.b }
    }
}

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
