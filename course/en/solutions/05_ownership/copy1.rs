// 🦀 copy1 — Copy and Clone (solution)

#[derive(Debug, PartialEq, Clone, Copy)]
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
