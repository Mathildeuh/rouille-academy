use donjon::{Objet, Personnage};

#[test]
fn potion() {
    let mut p = Personnage::nouveau("Ferris", 30, 5, 0);
    p.subir(20);
    p.inventaire.push(Objet::Potion(15));
    assert_eq!(p.utiliser(0), Ok(()));
    assert_eq!(p.pv, 25);
    assert!(p.inventaire.is_empty());
}

#[test]
fn equipement() {
    let mut p = Personnage::nouveau("Ferris", 30, 5, 1);
    p.inventaire = vec![Objet::Epee(3), Objet::Bouclier(2), Objet::Potion(1)];
    p.utiliser(1).unwrap();
    assert_eq!(p.defense, 3);
    p.utiliser(0).unwrap();
    assert_eq!(p.attaque, 8);
    assert_eq!(p.inventaire, vec![Objet::Potion(1)]);
}

#[test]
fn objet_introuvable() {
    let mut p = Personnage::nouveau("Ferris", 30, 5, 1);
    assert_eq!(p.utiliser(0), Err("objet introuvable".to_string()));
}
