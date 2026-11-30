// 🦀 structs2 — Méthodes avec impl
//
// Les méthodes se définissent dans un bloc `impl NomDuType { ... }`.
//   - `&self`     : la méthode lit l'objet
//   - `&mut self` : la méthode modifie l'objet
//   - sans self   : fonction associée (comme un constructeur), appelée
//                   avec `Type::fonction()`
//
// Complète le bloc impl de `Rectangle`.

#[derive(Debug)]
struct Rectangle {
    largeur: u32,
    hauteur: u32,
}

impl Rectangle {
    // TODO : fn carre(cote: u32) -> Rectangle     (fonction associée)
    // TODO : fn aire(&self) -> u32
    // TODO : fn peut_contenir(&self, autre: &Rectangle) -> bool
    //        (vrai si `autre` est strictement plus petit dans les deux dimensions)
    // TODO : fn agrandir(&mut self, facteur: u32)  (multiplie les deux côtés)
}

fn main() {
    let r = Rectangle { largeur: 3, hauteur: 4 };
    println!("{:?} a une aire de {}", r, r.aire());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aire() {
        assert_eq!(Rectangle { largeur: 3, hauteur: 4 }.aire(), 12);
        assert_eq!(Rectangle::carre(5).aire(), 25);
    }

    #[test]
    fn contenir() {
        let grand = Rectangle { largeur: 10, hauteur: 8 };
        assert!(grand.peut_contenir(&Rectangle::carre(5)));
        assert!(!grand.peut_contenir(&Rectangle { largeur: 11, hauteur: 1 }));
    }

    #[test]
    fn agrandir() {
        let mut r = Rectangle { largeur: 2, hauteur: 3 };
        r.agrandir(3);
        assert_eq!((r.largeur, r.hauteur), (6, 9));
    }
}
