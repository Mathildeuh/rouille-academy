// 🦀 structs2 — Methods with impl
//
// Methods are defined in an `impl TypeName { ... }` block.
//   - `&self`     : the method reads the object
//   - `&mut self` : the method modifies the object
//   - no self     : associated function (like a constructor), called
//                   with `Type::function()`
//
// Complete the impl block of `Rectangle`.

#[derive(Debug)]
struct Rectangle {
    largeur: u32,
    hauteur: u32,
}

impl Rectangle {
    // TODO: fn carre(cote: u32) -> Rectangle     (associated function: a square)
    // TODO: fn aire(&self) -> u32                (area)
    // TODO: fn peut_contenir(&self, autre: &Rectangle) -> bool   (can hold)
    //       (true if `autre` is strictly smaller in both dimensions)
    // TODO: fn agrandir(&mut self, facteur: u32)  (enlarge: multiplies both sides)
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
