// 🦀 rc1 — Rc<T> : plusieurs propriétaires
//
// `Rc<T>` (Reference Counted) permet à PLUSIEURS variables de posséder la
// même valeur. `Rc::clone(&x)` ne copie pas la donnée : il incrémente un
// compteur. La valeur est libérée quand le dernier propriétaire disparaît.
//
// Deux équipes partagent le même terrain. Fais compiler le code en
// utilisant `Rc<Terrain>` et `Rc::clone`.

use std::rc::Rc;

#[derive(Debug)]
struct Terrain {
    nom: String,
}

struct Equipe {
    nom: String,
    terrain: Terrain,
}

fn creer_equipes() -> (Equipe, Equipe) {
    let stade = Terrain { nom: "Stade Ferris".into() };
    let a = Equipe { nom: "Crabes".into(), terrain: stade };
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
