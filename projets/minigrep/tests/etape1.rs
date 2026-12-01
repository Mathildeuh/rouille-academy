use minigrep::{chercher, chercher_sans_casse};

const POEME: &str = "Rust est rapide.\nLe crabe est rouge.\nrust ne rouille pas.\nFerris aime RUST.";

#[test]
fn trouve_les_lignes_et_leur_numero() {
    assert_eq!(chercher("est", POEME), vec![(1, "Rust est rapide."), (2, "Le crabe est rouge.")]);
    assert_eq!(chercher("crabe", POEME), vec![(2, "Le crabe est rouge.")]);
}

#[test]
fn respecte_les_majuscules() {
    assert_eq!(chercher("Rust", POEME), vec![(1, "Rust est rapide.")]);
    assert_eq!(chercher("python", POEME), vec![]);
}

#[test]
fn sans_casse() {
    assert_eq!(
        chercher_sans_casse("rUsT", POEME),
        vec![(1, "Rust est rapide."), (3, "rust ne rouille pas."), (4, "Ferris aime RUST.")]
    );
}

#[test]
fn les_lignes_empruntent_le_texte() {
    let texte = String::from("un\ndeux\ntrois");
    let trouvees = chercher("e", &texte);
    // la ligne renvoyée pointe dans `texte` : aucune copie
    assert_eq!(trouvees[0].1.as_ptr(), texte["un\n".len()..].as_ptr());
}
