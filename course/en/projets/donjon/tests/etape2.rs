use donjon::{fight, Character, FightResult};

#[test]
fn simple_fight() {
    let mut hero = Character::new("Ferris", 30, 8, 2);
    let mut goblin = Character::new("Goblin", 20, 5, 1);
    // Ferris deals 7 per turn: 20 → 13 → 6 → 0 (3rd turn).
    // The goblin deals 3 per turn and strikes back twice: 30 → 27 → 24.
    let r = fight(&mut hero, &mut goblin);
    assert_eq!(r, FightResult { winner: "Ferris".into(), turns: 3 });
    assert_eq!(hero.hp, 24);
    assert_eq!(goblin.hp, 0);
}

#[test]
fn defender_can_win() {
    let mut weak = Character::new("Rat", 4, 1, 0);
    let mut dragon = Character::new("Dragon", 100, 50, 10);
    let r = fight(&mut weak, &mut dragon);
    assert_eq!(r.winner, "Dragon");
    assert_eq!(r.turns, 1);
    assert_eq!(dragon.hp, 99);
}
