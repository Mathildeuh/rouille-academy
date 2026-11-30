// 🦀 modules2 — use, chemins et structs publiques (solution)

mod banque {
    pub struct Compte {
        pub titulaire: String,
        solde: i64,
    }

    impl Compte {
        pub fn ouvrir(titulaire: &str) -> Compte {
            Compte { titulaire: titulaire.to_string(), solde: 0 }
        }

        pub fn deposer(&mut self, montant: i64) {
            self.solde += montant;
        }

        pub fn solde(&self) -> i64 {
            self.solde
        }
    }

    pub mod guichet {
        use super::Compte;

        pub fn compte_de_bienvenue(nom: &str) -> Compte {
            let mut c = Compte::ouvrir(nom);
            c.deposer(10);
            c
        }
    }
}

use banque::Compte;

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
