use donjon::Personnage;

#[test]
fn degats_et_defense() {
    let mut p = Personnage::nouveau("Ferris", 30, 5, 2);
    assert_eq!(p.subir(10), 8);
    assert_eq!(p.pv, 22);
    // jamais moins de 1 dégât
    assert_eq!(p.subir(1), 1);
    assert_eq!(p.pv, 21);
    assert!(p.est_vivant());
}

#[test]
fn mort() {
    let mut p = Personnage::nouveau("Gobelin", 5, 3, 0);
    assert_eq!(p.subir(100), 5);
    assert_eq!(p.pv, 0);
    assert!(!p.est_vivant());
}

#[test]
fn soins() {
    let mut p = Personnage::nouveau("Ferris", 30, 5, 0);
    p.subir(10);
    assert_eq!(p.soigner(4), 4);
    assert_eq!(p.soigner(100), 6);
    assert_eq!(p.pv, 30);
}
