// 🦀 enums1 — enum and exhaustive match
//
// An `enum` lists every possible value of a type.
// A `match` must handle EVERY variant: the compiler checks
// that no case is forgotten. It's a great protection against bugs!

#[derive(Debug, PartialEq, Clone, Copy)]
enum Direction {
    Nord,
    Sud,
    Est,
    Ouest,
}

fn oppose(d: Direction) -> Direction {
    match d {
        Direction::Nord => Direction::Sud,
        Direction::Sud => Direction::Nord,
    }
}

fn main() {
    println!("{:?}", oppose(Direction::Est));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opposes() {
        assert_eq!(oppose(Direction::Nord), Direction::Sud);
        assert_eq!(oppose(Direction::Est), Direction::Ouest);
        assert_eq!(oppose(Direction::Ouest), Direction::Est);
        assert_eq!(oppose(Direction::Sud), Direction::Nord);
    }
}
