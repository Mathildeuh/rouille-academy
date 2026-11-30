// 🦀 structs1 — Définir une struct
//
// Une struct regroupe des données nommées :
//     struct Joueur { nom: String, score: u32 }
//
// Définis la struct `Personnage` avec trois champs :
//   - nom   : String
//   - vie   : u32
//   - niveau: u8
// pour que le reste du code compile.

// TODO : définis `Personnage` ici.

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
