// 🦀 copy1 — Copy and Clone
//
// Small simple types (integers, f64, bool, char…) implement `Copy`:
// they are copied instead of moved. A struct can be too if
// you ask for it: `#[derive(Clone, Copy)]`… as long as ALL its fields
// are Copy themselves.
//
// Make this code compile by making `Point` copyable (a single line to change).

#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn deplacer(p: Point, dx: i32) -> Point {
    Point { x: p.x + dx, y: p.y }
}

fn trajet() -> (Point, Point) {
    let depart = Point { x: 0, y: 0 };
    let arrivee = deplacer(depart, 5);
    (depart, arrivee)
}

fn main() {
    println!("{:?}", trajet());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depart_intact() {
        let (a, b) = trajet();
        assert_eq!(a, Point { x: 0, y: 0 });
        assert_eq!(b, Point { x: 5, y: 0 });
    }
}
