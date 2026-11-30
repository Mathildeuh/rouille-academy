// 🦀 modules2 — use, paths and public structs
//
// - `use path::to::Item;` saves you from repeating the full path.
// - `super::` means the parent module, `crate::` the crate root.
// - A `pub` struct doesn't necessarily have public fields: each field
//   must be marked `pub` separately!
//
// 1. Add a `use` so you can write `Compte::ouvrir(...)` (account, open) in main.
// 2. Make public what needs to be (but `solde` (balance) stays private:
//    it's only read through the `solde()` method).
// 3. In `banque::guichet` (bank, counter), use `super::` to reach `Compte`.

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
