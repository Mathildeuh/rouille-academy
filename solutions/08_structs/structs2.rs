// 🦀 structs2 — Méthodes avec impl (solution)

#[derive(Debug)]
struct Rectangle {
    largeur: u32,
    hauteur: u32,
}

impl Rectangle {
    fn carre(cote: u32) -> Rectangle {
        Rectangle { largeur: cote, hauteur: cote }
    }

    fn aire(&self) -> u32 {
        self.largeur * self.hauteur
    }

    fn peut_contenir(&self, autre: &Rectangle) -> bool {
        self.largeur > autre.largeur && self.hauteur > autre.hauteur
    }

    fn agrandir(&mut self, facteur: u32) {
        self.largeur *= facteur;
        self.hauteur *= facteur;
    }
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
