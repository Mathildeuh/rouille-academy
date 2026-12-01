use chat::{analyser, Commande, ErreurCommande};

#[test]
fn les_commandes() {
    assert_eq!(analyser("/nick ferris"), Ok(Commande::Pseudo("ferris".into())));
    assert_eq!(analyser("  /join #rust  "), Ok(Commande::Rejoindre("#rust".into())));
    assert_eq!(analyser("/msg bob salut toi"), Ok(Commande::Prive { a: "bob".into(), texte: "salut toi".into() }));
    assert_eq!(analyser("/quit"), Ok(Commande::Quitter));
}

#[test]
fn un_message() {
    assert_eq!(analyser("bonjour tout le monde"), Ok(Commande::Message("bonjour tout le monde".into())));
    assert_eq!(analyser("  ça va ?  "), Ok(Commande::Message("ça va ?".into())));
}

#[test]
fn les_erreurs() {
    assert_eq!(analyser(""), Err(ErreurCommande::Vide));
    assert_eq!(analyser("   "), Err(ErreurCommande::Vide));
    assert_eq!(analyser("/danse"), Err(ErreurCommande::Inconnue("danse".into())));
    assert_eq!(analyser("/nick"), Err(ErreurCommande::ArgumentManquant("nick".into())));
    assert_eq!(analyser("/join"), Err(ErreurCommande::ArgumentManquant("join".into())));
    assert_eq!(analyser("/msg bob"), Err(ErreurCommande::ArgumentManquant("msg".into())));
    assert_eq!(analyser("/join rust"), Err(ErreurCommande::SalonInvalide("rust".into())));
    assert_eq!(analyser("/join #"), Err(ErreurCommande::SalonInvalide("#".into())));
}
