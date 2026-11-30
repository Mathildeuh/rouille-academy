// Bug du jour : Le dépôt (solution)

struct Compte {
    solde: u32,
}

impl Compte {
    fn depose(&mut self, montant: u32) {
        self.solde += montant;
    }
}

fn main() {
    let mut c = Compte { solde: 10 };
    c.depose(5);
    println!("{}", c.solde);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        let mut c = Compte { solde: 10 };
        c.depose(5);
        c.depose(1);
        assert_eq!(c.solde, 16);
    }
}
