// 🦀 traits4 — Trait objects: dyn Trait
//
// To store values of DIFFERENT types that share a trait in
// one collection, you use "trait objects": `Box<dyn Trait>`.
// The method call is then resolved at runtime.
//
// 1. The `shapes` vector must hold a Square AND a Circle:
//    change its type to `Vec<Box<dyn Shape>>`.
// 2. Complete `total_area`.

trait Shape {
    fn area(&self) -> f64;
}

struct Square(f64);
struct Circle(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.0 * self.0 // an approximation of π to keep it simple!
    }
}

fn shapes() -> Vec<Square> {
    vec![Box::new(Square(2.0)), Box::new(Circle(1.0))]
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    todo!()
}

fn main() {
    println!("{}", total_area(&shapes()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total() {
        assert_eq!(total_area(&shapes()), 7.0);
        assert_eq!(total_area(&[]), 0.0);
    }
}
