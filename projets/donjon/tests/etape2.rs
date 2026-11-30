use donjon::{combat, Personnage, ResultatCombat};

#[test]
fn combat_simple() {
    let mut heros = Personnage::nouveau("Ferris", 30, 8, 2);
    let mut gobelin = Personnage::nouveau("Gobelin", 20, 5, 1);
    // Ferris inflige 7 par tour : 20 → 13 → 6 → 0 (3e tour).
    // Le gobelin inflige 3 par tour et riposte 2 fois : 30 → 27 → 24.
    let r = combat(&mut heros, &mut gobelin);
    assert_eq!(r, ResultatCombat { vainqueur: "Ferris".into(), tours: 3 });
    assert_eq!(heros.pv, 24);
    assert_eq!(gobelin.pv, 0);
}

#[test]
fn le_defenseur_peut_gagner() {
    let mut faible = Personnage::nouveau("Rat", 4, 1, 0);
    let mut dragon = Personnage::nouveau("Dragon", 100, 50, 10);
    let r = combat(&mut faible, &mut dragon);
    assert_eq!(r.vainqueur, "Dragon");
    assert_eq!(r.tours, 1);
    assert_eq!(dragon.pv, 99);
}
