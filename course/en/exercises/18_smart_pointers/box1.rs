// 🦀 box1 — Box<T> and recursive types
//
// `Box<T>` puts a value on the heap and keeps a fixed-size
// pointer. Essential for recursive types: without Box, a `List`
// holding a `List` would have an infinite size!
//
// 1. Fix the definition of `List` with a Box.
// 2. Complete `sum` (recursive) and `length`.

#[derive(Debug)]
enum List {
    Element(i32, List),
    Empty,
}

use List::{Element, Empty};

fn sum(l: &List) -> i32 {
    todo!()
}

fn length(l: &List) -> usize {
    todo!()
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
