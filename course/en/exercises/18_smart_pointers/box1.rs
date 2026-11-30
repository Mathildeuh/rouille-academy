// 🦀 box1 — Box<T> and recursive types
//
// `Box<T>` puts a value on the heap and keeps a fixed-size
// pointer. Essential for recursive types: without Box, a `Liste`
// holding a `Liste` would have an infinite size!
//
// 1. Fix the definition of `Liste` with a Box.
// 2. Complete `somme` (sum, recursive) and `longueur` (length).

#[derive(Debug)]
enum Liste {
    Element(i32, Liste),
    Vide,
}

use Liste::{Element, Vide};

fn somme(l: &Liste) -> i32 {
    todo!()
}

fn longueur(l: &Liste) -> usize {
    todo!()
}

fn exemple() -> Liste {
    Element(1, Box::new(Element(2, Box::new(Element(3, Box::new(Vide))))))
}

fn main() {
    println!("{:?}", exemple());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculs() {
        assert_eq!(somme(&exemple()), 6);
        assert_eq!(longueur(&exemple()), 3);
        assert_eq!(somme(&Vide), 0);
    }
}
