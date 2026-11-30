// 🦀 enums1 — enum et match exhaustif (solution)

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
        Direction::Est => Direction::Ouest,
        Direction::Ouest => Direction::Est,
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
