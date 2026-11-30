// 🦀 box1 — Box<T> et les types récursifs
//
// `Box<T>` place une valeur sur le tas (heap) et garde un pointeur de taille
// fixe. Indispensable pour les types récursifs : sans Box, une `Liste`
// contenant une `Liste` aurait une taille infinie !
//
// 1. Corrige la définition de `Liste` avec une Box.
// 2. Complète `somme` (récursive) et `longueur`.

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
