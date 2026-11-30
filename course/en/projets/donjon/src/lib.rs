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
pub enum Object {
    /// Gives back this many hit points (without going over the maximum).
    Potion(u32),
    /// Adds this bonus to the attack.
    Sword(u32),
    /// Adds this bonus to the defence.
    Shield(u32),
}

#[derive(Debug, Clone)]
pub struct Character {
    pub name: String,
    pub hp: u32,
    pub max_hp: u32,
    pub attack: u32,
    pub defense: u32,
    pub inventory: Vec<Object>,
}

#[derive(Debug, PartialEq)]
pub struct FightResult {
    pub winner: String,
    pub turns: u32,
}

impl Character {
    pub fn new(name: &str, hp: u32, attack: u32, defense: u32) -> Self {
        Character { name: name.to_string(), hp, max_hp: hp, attack, defense, inventory: Vec::new() }
    }

    // ------------------------------------------------------------ step 1

    pub fn is_alive(&self) -> bool {
        todo!("step 1")
    }

    /// Takes an attack of strength `power`.
    /// Actual damage = strength - defence, but always AT LEAST 1.
    /// Hit points never go below 0. Returns the damage actually taken
    /// (e.g. 3 hit points left and 10 damage → returns 3).
    pub fn take_hit(&mut self, power: u32) -> u32 {
        todo!("step 1")
    }

    /// Gives back hit points without going over max_hp. Returns the hit points actually given back.
    pub fn heal(&mut self, amount: u32) -> u32 {
        todo!("step 1")
    }

    // ------------------------------------------------------------ step 3

    /// Uses the item at position `index` in the inventory, then removes it.
    /// Error "item not found" (item not found) if the index doesn't exist.
    pub fn use_it(&mut self, index: usize) -> Result<(), String> {
        todo!("step 3")
    }
}

// ---------------------------------------------------------------- step 2

/// Turn-based fight: `a` attacks first (with its attack
/// value), then `b` strikes back if still alive, and so on.
/// One "turn" = a's attack + b's possible counter-attack.
/// The fight stops as soon as one of them drops to 0 hit points.
/// If both are already dead at the start… that doesn't happen in the tests.
pub fn fight(a: &mut Character, b: &mut Character) -> FightResult {
    todo!("step 2")
}
