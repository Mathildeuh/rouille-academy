// 🦀 enums1 — enum and exhaustive match
//
// An `enum` lists every possible value of a type.
// A `match` must handle EVERY variant: the compiler checks
// that no case is forgotten. It's a great protection against bugs!

#[derive(Debug, PartialEq, Clone, Copy)]
enum Direction {
    North,
    South,
    East,
    West,
}

fn opposite(d: Direction) -> Direction {
    match d {
        Direction::North => Direction::South,
        Direction::South => Direction::North,
    }
}

fn main() {
    println!("{:?}", opposite(Direction::East));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opposites() {
        assert_eq!(opposite(Direction::North), Direction::South);
        assert_eq!(opposite(Direction::East), Direction::West);
        assert_eq!(opposite(Direction::West), Direction::East);
        assert_eq!(opposite(Direction::South), Direction::North);
    }
}
