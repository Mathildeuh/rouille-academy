// 🦀 traits1 — Implémenter un trait (solution)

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

impl Decrire for Crabe {
    fn decrire(&self) -> String {
        format!("{} a {} pattes", self.nom, self.pattes)
    }
}

impl Decrire for Robot {
    fn decrire(&self) -> String {
        format!("Robot modèle {}", self.modele)
    }
}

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
