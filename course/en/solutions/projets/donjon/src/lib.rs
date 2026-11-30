//! ⚔️ Mini-project: the dungeon (solution)

#[derive(Debug, Clone, PartialEq)]
pub enum Object {
    Potion(u32),
    Sword(u32),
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

    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }

    pub fn take_hit(&mut self, power: u32) -> u32 {
        let damage = power.saturating_sub(self.defense).max(1).min(self.hp);
        self.hp -= damage;
        damage
    }

    pub fn heal(&mut self, amount: u32) -> u32 {
        let rendered = amount.min(self.max_hp - self.hp);
        self.hp += rendered;
        rendered
    }

    pub fn use_it(&mut self, index: usize) -> Result<(), String> {
        if index >= self.inventory.len() {
            return Err("item not found".to_string());
        }
        match self.inventory.remove(index) {
            Object::Potion(n) => {
                self.heal(n);
            }
            Object::Sword(n) => self.attack += n,
            Object::Shield(n) => self.defense += n,
        }
        Ok(())
    }
}

pub fn fight(a: &mut Character, b: &mut Character) -> FightResult {
    let mut turns = 0;
    loop {
        turns += 1;
        b.take_hit(a.attack);
        if !b.is_alive() {
            return FightResult { winner: a.name.clone(), turns };
        }
        a.take_hit(b.attack);
        if !a.is_alive() {
            return FightResult { winner: b.name.clone(), turns };
        }
    }
}
