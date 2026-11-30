// 🦀 structs1 — Defining a struct
//
// A struct groups named data:
//     struct Joueur { nom: String, score: u32 }
//
// Define the struct `Personnage` (character) with three fields:
//   - nom   : String   (name)
//   - vie   : u32      (life)
//   - niveau: u8       (level)
// so the rest of the code compiles.

// TODO: define `Personnage` here.

fn heros() -> Personnage {
    Personnage { nom: String::from("Ferris"), vie: 100, niveau: 1 }
}

fn main() {
    let h = heros();
    println!("{} a {} PV", h.nom, h.vie);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creation() {
        let h = heros();
        assert_eq!(h.nom, "Ferris");
        assert_eq!(h.vie, 100);
        assert_eq!(h.niveau, 1);
    }
}
