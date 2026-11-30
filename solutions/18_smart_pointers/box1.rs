// 🦀 box1 — Box<T> et les types récursifs (solution)

#[derive(Debug)]
enum Liste {
    Element(i32, Box<Liste>),
    Vide,
}

use Liste::{Element, Vide};

fn somme(l: &Liste) -> i32 {
    match l {
        Element(v, reste) => v + somme(reste),
        Vide => 0,
    }
}

fn longueur(l: &Liste) -> usize {
    match l {
        Element(_, reste) => 1 + longueur(reste),
        Vide => 0,
    }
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
