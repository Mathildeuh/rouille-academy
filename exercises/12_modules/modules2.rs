// 🦀 modules2 — use, chemins et structs publiques
//
// - `use chemin::vers::Element;` évite de répéter le chemin complet.
// - `super::` désigne le module parent, `crate::` la racine de la crate.
// - Une struct `pub` n'a pas forcément des champs publics : chaque champ
//   doit être marqué `pub` séparément !
//
// 1. Ajoute un `use` pour pouvoir écrire `Compte::ouvrir(...)` dans main.
// 2. Rends public ce qui doit l'être (mais `solde` reste privé :
//    on ne le lit qu'à travers la méthode `solde()`).
// 3. Dans `banque::guichet`, utilise `super::` pour appeler `Compte`.

mod banque {
    struct Compte {
        titulaire: String,
        solde: i64,
    }

    impl Compte {
        fn ouvrir(titulaire: &str) -> Compte {
            Compte { titulaire: titulaire.to_string(), solde: 0 }
        }

        fn deposer(&mut self, montant: i64) {
            self.solde += montant;
        }

        fn solde(&self) -> i64 {
            self.solde
        }
    }

    mod guichet {
        fn compte_de_bienvenue(nom: &str) -> Compte {
            let mut c = Compte::ouvrir(nom);
            c.deposer(10);
            c
        }
    }
}

fn main() {
    let mut c = Compte::ouvrir("Ferris");
    c.deposer(100);
    println!("{} a {} €", c.titulaire, c.solde());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depots() {
        let mut c = Compte::ouvrir("Ferris");
        c.deposer(100);
        c.deposer(-30);
        assert_eq!(c.solde(), 70);
        assert_eq!(c.titulaire, "Ferris");
    }

    #[test]
    fn bienvenue() {
        let c = banque::guichet::compte_de_bienvenue("Léa");
        assert_eq!(c.solde(), 10);
    }
}
