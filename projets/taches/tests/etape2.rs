use taches::{ListeTaches, Priorite};

fn exemple() -> ListeTaches {
    let mut l = ListeTaches::nouvelle();
    l.ajouter("Lire la doc de Rust", Priorite::Normale); // 1
    l.ajouter("Payer le loyer", Priorite::Haute); // 2
    l.ajouter("Arroser les plantes", Priorite::Basse); // 3
    l.ajouter("Écrire des tests RUST", Priorite::Haute); // 4
    l.ajouter("Sortir le chat", Priorite::Normale); // 5
    l.terminer(5).unwrap();
    l
}

#[test]
fn tri_par_priorite() {
    let l = exemple();
    let ids: Vec<u32> = l.par_priorite().iter().map(|t| t.id).collect();
    assert_eq!(ids, vec![2, 4, 1, 3]);
}

#[test]
fn recherche_sans_casse() {
    let l = exemple();
    let ids: Vec<u32> = l.rechercher("rust").iter().map(|t| t.id).collect();
    assert_eq!(ids, vec![1, 4]);
    assert!(l.rechercher("python").is_empty());
}

#[test]
fn statistiques() {
    assert_eq!(exemple().stats(), (1, 5));
    assert_eq!(ListeTaches::nouvelle().stats(), (0, 0));
}
