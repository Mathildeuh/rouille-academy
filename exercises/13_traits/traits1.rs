// 🦀 traits1 — Implémenter un trait
//
// Un trait décrit un COMPORTEMENT : une liste de méthodes qu'un type
// promet de fournir. On l'implémente avec `impl Trait for Type { ... }`.
//
// Implémente `Decrire` pour `Crabe` et pour `Robot` :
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

// TODO : impl Decrire for Crabe
// TODO : impl Decrire for Robot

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
