// 🦀 box1 — Box<T> and recursive types (solution)

#[derive(Debug)]
enum List {
    Element(i32, Box<List>),
    Empty,
}

use List::{Element, Empty};

fn sum(l: &List) -> i32 {
    match l {
        Element(v, rest) => v + sum(rest),
        Empty => 0,
    }
}

fn length(l: &List) -> usize {
    match l {
        Element(_, rest) => 1 + length(rest),
        Empty => 0,
    }
}

fn example() -> List {
    Element(1, Box::new(Element(2, Box::new(Element(3, Box::new(Empty))))))
}

fn main() {
    println!("{:?}", example());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculations() {
        assert_eq!(sum(&example()), 6);
        assert_eq!(length(&example()), 3);
        assert_eq!(sum(&Empty), 0);
    }
}
