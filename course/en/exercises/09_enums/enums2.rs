// 🦀 enums2 — Variants with data
//
// Each variant of an enum can carry its own data:
//     enum Shape { Circle(f64), Rectangle { l: f64, h: f64 } }
// The `match` lets you get them back (destructuring).
//
// Complete `area` for the three shapes.
// (Area of a triangle with base b and height h: b * h / 2)

use std::f64::consts::PI;

enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

fn area(f: &Shape) -> f64 {
    match f {
        Shape::Circle(r) => PI * r * r,
        // TODO: the two other shapes
    }
}

fn main() {
    println!("{}", area(&Shape::Circle(1.0)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas() {
        assert!((area(&Shape::Circle(1.0)) - PI).abs() < 1e-9);
        assert_eq!(area(&Shape::Rectangle { width: 3.0, height: 4.0 }), 12.0);
        assert_eq!(area(&Shape::Triangle { base: 6.0, height: 2.0 }), 6.0);
    }
}
