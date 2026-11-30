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

fn shift_by(p: Point, dx: i32) -> Point {
    Point { x: p.x + dx, y: p.y }
}

fn trip() -> (Point, Point) {
    let start = Point { x: 0, y: 0 };
    let end = shift_by(start, 5);
    (start, end)
}

fn main() {
    println!("{:?}", trip());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_intact() {
        let (a, b) = trip();
        assert_eq!(a, Point { x: 0, y: 0 });
        assert_eq!(b, Point { x: 5, y: 0 });
    }
}
