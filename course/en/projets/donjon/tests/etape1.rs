use donjon::Character;

#[test]
fn damage_and_defense() {
    let mut p = Character::new("Ferris", 30, 5, 2);
    assert_eq!(p.take_hit(10), 8);
    assert_eq!(p.hp, 22);
    // never less than 1 damage
    assert_eq!(p.take_hit(1), 1);
    assert_eq!(p.hp, 21);
    assert!(p.is_alive());
}

#[test]
fn dead() {
    let mut p = Character::new("Goblin", 5, 3, 0);
    assert_eq!(p.take_hit(100), 5);
    assert_eq!(p.hp, 0);
    assert!(!p.is_alive());
}

#[test]
fn healing() {
    let mut p = Character::new("Ferris", 30, 5, 0);
    p.take_hit(10);
    assert_eq!(p.heal(4), 4);
    assert_eq!(p.heal(100), 6);
    assert_eq!(p.hp, 30);
}
