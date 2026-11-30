//! ⚔️ Mini-project: the dungeon
//!
//! The engine of a small turn-based role-playing game, in 3 steps:
//!
//!   1. the character: hit points (PV), damage, healing (methods, &mut self)
//!   2. the fight: two characters battle until the end
//!   3. the inventory: potions, swords and shields (enums, Vec, Result)
//!
//! Everything is deterministic (no randomness) so the tests are reliable.

#[derive(Debug, Clone, PartialEq)]
pub enum Objet {
    /// Gives back this many hit points (without going over the maximum).
    Potion(u32),
    /// Adds this bonus to the attack.
    Epee(u32),
    /// Adds this bonus to the defence.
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

    // ------------------------------------------------------------ step 1

    pub fn est_vivant(&self) -> bool {
        todo!("étape 1")
    }

    /// Takes an attack of strength `puissance`.
    /// Actual damage = strength - defence, but always AT LEAST 1.
    /// Hit points never go below 0. Returns the damage actually taken
    /// (e.g. 3 hit points left and 10 damage → returns 3).
    pub fn subir(&mut self, puissance: u32) -> u32 {
        todo!("étape 1")
    }

    /// Gives back hit points without going over pv_max. Returns the hit points actually given back.
    pub fn soigner(&mut self, montant: u32) -> u32 {
        todo!("étape 1")
    }

    // ------------------------------------------------------------ step 3

    /// Uses the item at position `index` in the inventory, then removes it.
    /// Error "objet introuvable" (item not found) if the index doesn't exist.
    pub fn utiliser(&mut self, index: usize) -> Result<(), String> {
        todo!("étape 3")
    }
}

// ---------------------------------------------------------------- step 2

/// Turn-based fight: `a` attacks first (with its attack
/// value), then `b` strikes back if still alive, and so on.
/// One "turn" = a's attack + b's possible counter-attack.
/// The fight stops as soon as one of them drops to 0 hit points.
/// If both are already dead at the start… that doesn't happen in the tests.
pub fn combat(a: &mut Personnage, b: &mut Personnage) -> ResultatCombat {
    todo!("étape 2")
}
