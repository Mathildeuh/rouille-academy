use chat::{Envoi, Serveur};

fn envoi(a: u32, texte: &str) -> Envoi {
    Envoi { a, texte: texte.into() }
}

#[test]
fn connexion() {
    let mut s = Serveur::nouveau();
    assert_eq!(s.connecter(), 1);
    assert_eq!(s.connecter(), 2);
    assert_eq!(s.pseudo(2), Some("invite2"));
    assert_eq!(s.salon(1), Some("#accueil"));
    assert_eq!(s.membres("#accueil"), vec!["invite1", "invite2"]);
    assert_eq!(s.pseudo(9), None);
}

#[test]
fn pseudo_unique() {
    let mut s = Serveur::nouveau();
    let a = s.connecter();
    let b = s.connecter();
    assert_eq!(s.traiter(a, "/nick ferris"), vec![envoi(a, "* tu t'appelles maintenant ferris")]);
    assert_eq!(s.traiter(b, "/nick ferris"), vec![envoi(b, "! pseudo déjà pris : ferris")]);
    assert_eq!(s.pseudo(b), Some("invite2"));
    // reprendre son propre pseudo, c'est permis
    assert_eq!(s.traiter(a, "/nick ferris"), vec![envoi(a, "* tu t'appelles maintenant ferris")]);
}

#[test]
fn salons() {
    let mut s = Serveur::nouveau();
    let a = s.connecter();
    let b = s.connecter();
    s.traiter(b, "/nick bob");
    assert_eq!(s.traiter(b, "/join #rust"), vec![envoi(b, "* tu as rejoint #rust")]);
    assert_eq!(s.salon(b), Some("#rust"));
    assert_eq!(s.membres("#rust"), vec!["bob"]);
    assert_eq!(s.membres("#accueil"), vec!["invite1"]);
    let _ = a;
}

#[test]
fn erreurs_au_client() {
    let mut s = Serveur::nouveau();
    let a = s.connecter();
    assert_eq!(s.traiter(a, "/danse"), vec![envoi(a, "! commande inconnue : /danse")]);
    assert_eq!(s.traiter(a, "/nick"), vec![envoi(a, "! il manque un argument à /nick")]);
    assert_eq!(s.traiter(a, "/join rust"), vec![envoi(a, "! salon invalide : rust")]);
    assert_eq!(s.traiter(a, "   "), vec![]);
    assert_eq!(s.traiter(42, "/nick fantome"), vec![]);
}
