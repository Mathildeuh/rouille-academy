use chat::{Envoi, Serveur};

fn envoi(a: u32, texte: &str) -> Envoi {
    Envoi { a, texte: texte.into() }
}

/// Trois clients : ferris et bob dans #rust, carla dans #accueil.
fn serveur() -> Serveur {
    let mut s = Serveur::nouveau();
    for (nom, salon) in [("ferris", "#rust"), ("carla", "#accueil"), ("bob", "#rust")] {
        let id = s.connecter();
        s.traiter(id, &format!("/nick {nom}"));
        s.traiter(id, &format!("/join {salon}"));
    }
    s
}

#[test]
fn un_message_va_aux_autres_du_salon() {
    let mut s = serveur();
    assert_eq!(s.traiter(1, "salut les crabes"), vec![envoi(3, "[#rust] ferris: salut les crabes")]);
    assert_eq!(s.traiter(2, "il y a quelqu'un ?"), vec![]);
}

#[test]
fn les_envois_sont_tries() {
    let mut s = serveur();
    s.traiter(2, "/join #rust");
    assert_eq!(s.traiter(3, "coucou"), vec![envoi(1, "[#rust] bob: coucou"), envoi(2, "[#rust] bob: coucou")]);
}

#[test]
fn message_prive() {
    let mut s = serveur();
    assert_eq!(s.traiter(2, "/msg ferris tu es là ?"), vec![envoi(1, "(privé) carla: tu es là ?")]);
    assert_eq!(s.traiter(2, "/msg zoe salut"), vec![envoi(2, "! personne ne s'appelle zoe")]);
}

#[test]
fn quitter() {
    let mut s = serveur();
    assert_eq!(s.traiter(1, "/quit"), vec![envoi(3, "* ferris est parti")]);
    assert_eq!(s.pseudo(1), None);
    assert_eq!(s.membres("#rust"), vec!["bob"]);
    // parti : plus rien ne passe
    assert_eq!(s.traiter(1, "je reviens"), vec![]);
    // et son pseudo est libre
    let id = s.connecter();
    assert_eq!(id, 4);
    assert_eq!(s.traiter(id, "/nick ferris"), vec![envoi(4, "* tu t'appelles maintenant ferris")]);
}
