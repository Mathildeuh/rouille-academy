// 🦀 rc1 — Rc<T> : plusieurs propriétaires (solution)

use std::rc::Rc;

#[derive(Debug)]
struct Terrain {
    nom: String,
}

struct Equipe {
    nom: String,
    terrain: Rc<Terrain>,
}

fn creer_equipes() -> (Equipe, Equipe) {
    let stade = Rc::new(Terrain { nom: "Stade Ferris".into() });
    let a = Equipe { nom: "Crabes".into(), terrain: Rc::clone(&stade) };
    let b = Equipe { nom: "Homards".into(), terrain: stade };
    (a, b)
}

fn main() {
    let (a, b) = creer_equipes();
    println!("{} et {} jouent au {}", a.nom, b.nom, a.terrain.nom);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_partage() {
        let (a, b) = creer_equipes();
        assert_eq!(a.terrain.nom, "Stade Ferris");
        assert!(Rc::ptr_eq(&a.terrain, &b.terrain), "les deux équipes doivent partager LE MÊME terrain");
        assert_eq!(Rc::strong_count(&a.terrain), 2);
    }
}
