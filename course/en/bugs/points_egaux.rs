// Bug of the day: Same spot
//
// `same_spot` tells whether two points have the same coordinates.
// This code does not compile. Fix it without touching the tests.

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn same_spot(a: &Point, b: &Point) -> bool {
    a == b
}

fn main() {
    println!("{}", same_spot(&Point { x: 1, y: 2 }, &Point { x: 1, y: 2 }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert!(same_spot(&Point { x: 1, y: 2 }, &Point { x: 1, y: 2 }));
        assert!(!same_spot(&Point { x: 1, y: 2 }, &Point { x: 1, y: 3 }));
    }
}
