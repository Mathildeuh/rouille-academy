// 🦀 traits4 — Trait objects: dyn Trait (solution)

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
        3.0 * self.0 * self.0
    }
}

fn shapes() -> Vec<Box<dyn Shape>> {
    vec![Box::new(Square(2.0)), Box::new(Circle(1.0))]
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|f| f.area()).sum()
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
