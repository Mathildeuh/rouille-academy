//! ⚔️ Mini-projet : le donjon
//!
//! Le moteur d'un petit jeu de rôle au tour par tour, en 3 étapes :
//!
//!   1. le personnage : points de vie, dégâts, soins (méthodes, &mut self)
//!   2. le combat : deux personnages s'affrontent jusqu'à la fin
//!   3. l'inventaire : potions, épées et boucliers (enums, Vec, Result)
//!
//! Tout est déterministe (pas de hasard) pour que les tests soient fiables.

#[derive(Debug, Clone, PartialEq)]
pub enum Objet {
    /// Rend ce nombre de PV (sans dépasser le maximum).
    Potion(u32),
    /// Ajoute ce bonus à l'attaque.
    Epee(u32),
    /// Ajoute ce bonus à la défense.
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

    // ------------------------------------------------------------ étape 1

    pub fn est_vivant(&self) -> bool {
        todo!("étape 1")
    }

    /// Subit une attaque de puissance `puissance`.
    /// Dégâts réels = puissance - défense, mais toujours AU MOINS 1.
    /// Les PV ne descendent jamais sous 0. Renvoie les dégâts réellement subis
    /// (ex. : 3 PV restants et 10 dégâts → renvoie 3).
    pub fn subir(&mut self, puissance: u32) -> u32 {
        todo!("étape 1")
    }

    /// Rend des PV sans dépasser pv_max. Renvoie les PV réellement rendus.
    pub fn soigner(&mut self, montant: u32) -> u32 {
        todo!("étape 1")
    }

    // ------------------------------------------------------------ étape 3

    /// Utilise l'objet à la position `index` de l'inventaire, puis le retire.
    /// Erreur "objet introuvable" si l'index n'existe pas.
    pub fn utiliser(&mut self, index: usize) -> Result<(), String> {
        todo!("étape 3")
    }
}

// ---------------------------------------------------------------- étape 2

/// Combat au tour par tour : `a` attaque en premier (avec sa valeur
/// d'attaque), puis `b` riposte s'il est encore vivant, et ainsi de suite.
/// Un « tour » = l'attaque de a + la riposte éventuelle de b.
/// Le combat s'arrête dès qu'un des deux tombe à 0 PV.
/// Si les deux sont déjà morts au départ… cela n'arrive pas dans les tests.
pub fn combat(a: &mut Personnage, b: &mut Personnage) -> ResultatCombat {
    todo!("étape 2")
}
