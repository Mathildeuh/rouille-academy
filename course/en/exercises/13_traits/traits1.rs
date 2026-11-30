// 🦀 traits1 — Implementing a trait
//
// A trait describes a BEHAVIOUR: a list of methods a type
// promises to provide. You implement it with `impl Trait for Type { ... }`.
//
// Implement `Decrire` (describe) for `Crabe` and for `Robot`:
//   - Crabe { nom: "Ferris", pattes: 10 } → "Ferris a 10 pattes"
//   - Robot { modele: "R2" }              → "Robot modèle R2"

trait Decrire {
    fn decrire(&self) -> String;
}

struct Crabe {
    nom: String,
    pattes: u32,
}

struct Robot {
    modele: String,
}

// TODO: impl Decrire for Crabe
// TODO: impl Decrire for Robot

fn presenter(chose: &impl Decrire) -> String {
    format!("Voici : {}", chose.decrire())
}

fn main() {
    let f = Crabe { nom: "Ferris".into(), pattes: 10 };
    println!("{}", presenter(&f));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crabe() {
        let f = Crabe { nom: "Ferris".into(), pattes: 10 };
        assert_eq!(presenter(&f), "Voici : Ferris a 10 pattes");
    }

    #[test]
    fn robot() {
        assert_eq!(Robot { modele: "R2".into() }.decrire(), "Robot modèle R2");
    }
}
