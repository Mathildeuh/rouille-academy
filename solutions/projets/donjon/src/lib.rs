//! ⚔️ Mini-projet : le donjon (solution)

#[derive(Debug, Clone, PartialEq)]
pub enum Objet {
    Potion(u32),
    Epee(u32),
    Bouclier(u32),
}

#[derive(Debug, Clone)]
pub struct Personnage {
    pub nom: String,
    pub pv: u32,
    pub pv_max: u32,
    pub attaque: u32,
    pub defense: u32,
    pub inventaire: Vec<Objet>,
}

#[derive(Debug, PartialEq)]
pub struct ResultatCombat {
    pub vainqueur: String,
    pub tours: u32,
}

impl Personnage {
    pub fn nouveau(nom: &str, pv: u32, attaque: u32, defense: u32) -> Self {
        Personnage { nom: nom.to_string(), pv, pv_max: pv, attaque, defense, inventaire: Vec::new() }
    }

    pub fn est_vivant(&self) -> bool {
        self.pv > 0
    }

    pub fn subir(&mut self, puissance: u32) -> u32 {
        let degats = puissance.saturating_sub(self.defense).max(1).min(self.pv);
        self.pv -= degats;
        degats
    }

    pub fn soigner(&mut self, montant: u32) -> u32 {
        let rendu = montant.min(self.pv_max - self.pv);
        self.pv += rendu;
        rendu
    }

    pub fn utiliser(&mut self, index: usize) -> Result<(), String> {
        if index >= self.inventaire.len() {
            return Err("objet introuvable".to_string());
        }
        match self.inventaire.remove(index) {
            Objet::Potion(n) => {
                self.soigner(n);
            }
            Objet::Epee(n) => self.attaque += n,
            Objet::Bouclier(n) => self.defense += n,
        }
        Ok(())
    }
}

pub fn combat(a: &mut Personnage, b: &mut Personnage) -> ResultatCombat {
    let mut tours = 0;
    loop {
        tours += 1;
        b.subir(a.attaque);
        if !b.est_vivant() {
            return ResultatCombat { vainqueur: a.nom.clone(), tours };
        }
        a.subir(b.attaque);
        if !a.est_vivant() {
            return ResultatCombat { vainqueur: b.nom.clone(), tours };
        }
    }
}
