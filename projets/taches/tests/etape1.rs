use taches::{ListeTaches, Priorite, TacheErreur};

#[test]
fn ajouter_et_lire() {
    let mut l = ListeTaches::nouvelle();
    let a = l.ajouter("Acheter du pain", Priorite::Haute);
    let b = l.ajouter("Apprendre Rust", Priorite::Normale);
    assert_eq!((a, b), (1, 2));
    let t = l.get(2).expect("la tâche 2 existe");
    assert_eq!(t.titre, "Apprendre Rust");
    assert!(!t.faite);
    assert!(l.get(3).is_none());
}

#[test]
fn terminer() {
    let mut l = ListeTaches::nouvelle();
    let id = l.ajouter("Ranger", Priorite::Basse);
    assert_eq!(l.terminer(id), Ok(()));
    assert!(l.get(id).unwrap().faite);
    assert_eq!(l.terminer(id), Err(TacheErreur::DejaFaite(id)));
    assert_eq!(l.terminer(99), Err(TacheErreur::Introuvable(99)));
}

#[test]
fn supprimer_et_restantes() {
    let mut l = ListeTaches::nouvelle();
    l.ajouter("A", Priorite::Basse);
    l.ajouter("B", Priorite::Basse);
    l.ajouter("C", Priorite::Basse);
    l.terminer(1).unwrap();
    let b = l.supprimer(2).unwrap();
    assert_eq!(b.titre, "B");
    assert_eq!(l.supprimer(2), Err(TacheErreur::Introuvable(2)));
    let titres: Vec<&str> = l.restantes().iter().map(|t| t.titre.as_str()).collect();
    assert_eq!(titres, vec!["C"]);
    // les identifiants ne sont jamais réutilisés
    assert_eq!(l.ajouter("D", Priorite::Basse), 4);
}
