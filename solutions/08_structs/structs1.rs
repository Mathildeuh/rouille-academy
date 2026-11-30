// 🦀 structs1 — Définir une struct (solution)

struct Personnage {
    nom: String,
    vie: u32,
    niveau: u8,
}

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
