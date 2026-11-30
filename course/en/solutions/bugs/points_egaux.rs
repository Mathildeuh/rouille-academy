// Bug of the day: Same spot (solution)

#[derive(Debug, PartialEq)]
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
