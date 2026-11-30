use donjon::{Object, Character};

#[test]
fn potion() {
    let mut p = Character::new("Ferris", 30, 5, 0);
    p.take_hit(20);
    p.inventory.push(Object::Potion(15));
    assert_eq!(p.use_it(0), Ok(()));
    assert_eq!(p.hp, 25);
    assert!(p.inventory.is_empty());
}

#[test]
fn gear() {
    let mut p = Character::new("Ferris", 30, 5, 1);
    p.inventory = vec![Object::Sword(3), Object::Shield(2), Object::Potion(1)];
    p.use_it(1).unwrap();
    assert_eq!(p.defense, 3);
    p.use_it(0).unwrap();
    assert_eq!(p.attack, 8);
    assert_eq!(p.inventory, vec![Object::Potion(1)]);
}

#[test]
fn item_not_found() {
    let mut p = Character::new("Ferris", 30, 5, 1);
    assert_eq!(p.use_it(0), Err("item not found".to_string()));
}
