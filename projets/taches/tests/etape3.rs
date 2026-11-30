use taches::{ListeTaches, Priorite, TacheErreur};

#[test]
fn sauvegarde() {
    let mut l = ListeTaches::nouvelle();
    l.ajouter("Acheter du pain", Priorite::Haute);
    l.ajouter("Apprendre Rust", Priorite::Basse);
    l.terminer(1).unwrap();
    assert_eq!(l.vers_texte(), "1|x|haute|Acheter du pain\n2| |basse|Apprendre Rust\n");
}

#[test]
fn aller_retour() {
    let texte = "3|x|normale|Lire | un livre\n\n7| |haute|Coder\n";
    let mut l = ListeTaches::depuis_texte(texte).unwrap();
    assert_eq!(l.get(3).unwrap().titre, "Lire | un livre");
    assert!(l.get(3).unwrap().faite);
    assert_eq!(l.get(7).unwrap().priorite, Priorite::Haute);
    assert_eq!(l.ajouter("Suivante", Priorite::Basse), 8);
    let relu = ListeTaches::depuis_texte(&l.vers_texte()).unwrap();
    assert_eq!(relu.stats(), (1, 3));
}

#[test]
fn lignes_invalides() {
    assert_eq!(ListeTaches::depuis_texte("1|x|haute|ok\nn'importe quoi").unwrap_err(), TacheErreur::LigneInvalide(2));
    assert_eq!(ListeTaches::depuis_texte("abc| |haute|t").unwrap_err(), TacheErreur::LigneInvalide(1));
    assert_eq!(ListeTaches::depuis_texte("1|?|haute|t").unwrap_err(), TacheErreur::LigneInvalide(1));
    assert_eq!(ListeTaches::depuis_texte("1| |urgente|t").unwrap_err(), TacheErreur::LigneInvalide(1));
}
