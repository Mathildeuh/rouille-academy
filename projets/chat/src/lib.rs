//! 💬 Projet ouvert : le serveur de chat
//!
//! Le cœur d'un serveur de discussion façon IRC, en 3 étapes :
//!
//!   1. les commandes : lire `/nick`, `/join`, `/msg`, `/quit` ou un message (enums, match, Result)
//!   2. les clients : pseudos uniques et salons (struct, BTreeMap)
//!   3. le routage : qui reçoit quoi quand quelqu'un parle, écrit en privé ou s'en va
//!
//! Pas de réseau ici : le serveur reçoit des lignes de texte et renvoie la liste des
//! messages à envoyer. Brancher un vrai `TcpListener` dessus est le bonus de la leçon.

use std::collections::BTreeMap;

// ---------------------------------------------------------------- étape 1

#[derive(Debug, Clone, PartialEq)]
pub enum Commande {
    /// `/nick ferris`
    Pseudo(String),
    /// `/join #rust`
    Rejoindre(String),
    /// `/msg bob salut toi`
    Prive { a: String, texte: String },
    /// `/quit`
    Quitter,
    /// une ligne qui ne commence pas par `/`
    Message(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ErreurCommande {
    /// une ligne vide (ou seulement des espaces)
    Vide,
    /// `/danse` → `Inconnue("danse")`
    Inconnue(String),
    /// `/nick` sans pseudo → `ArgumentManquant("nick")`
    ArgumentManquant(String),
    /// `/join rust` (un salon commence par `#`) → `SalonInvalide("rust")`
    SalonInvalide(String),
}

/// Lit une ligne tapée par un client. Les espaces autour de la ligne ne comptent pas.
/// Pour `/msg`, il faut un destinataire ET un texte, sinon `ArgumentManquant("msg")`.
pub fn analyser(ligne: &str) -> Result<Commande, ErreurCommande> {
    todo!("étape 1")
}

// ---------------------------------------------------------------- étape 2

pub type ClientId = u32;

/// Un message à envoyer au client `a`.
#[derive(Debug, Clone, PartialEq)]
pub struct Envoi {
    pub a: ClientId,
    pub texte: String,
}

/// À toi de choisir les champs ! Une `BTreeMap<ClientId, ...>` garde les clients
/// triés par numéro : pratique pour que les envois sortent toujours dans le même ordre.
pub struct Serveur {
    // ...
}

impl Serveur {
    pub fn nouveau() -> Self {
        todo!("étape 2")
    }

    /// Un nouveau client : numéros 1, 2, 3… Il s'appelle « invite<numéro> » et
    /// arrive dans le salon « #accueil ».
    pub fn connecter(&mut self) -> ClientId {
        todo!("étape 2")
    }

    pub fn pseudo(&self, client: ClientId) -> Option<&str> {
        todo!("étape 2")
    }

    pub fn salon(&self, client: ClientId) -> Option<&str> {
        todo!("étape 2")
    }

    /// Les pseudos des clients de ce salon, triés.
    pub fn membres(&self, salon: &str) -> Vec<String> {
        todo!("étape 2")
    }

    /// Traite une ligne tapée par `client` et renvoie les messages à envoyer.
    ///
    /// Étape 2 :
    /// - client inconnu ou ligne vide : rien ;
    /// - erreurs, au client lui-même : « ! commande inconnue : /danse »,
    ///   « ! il manque un argument à /nick », « ! salon invalide : rust » ;
    /// - `/nick p` : « * tu t'appelles maintenant p », ou « ! pseudo déjà pris : p » ;
    /// - `/join #s` : « * tu as rejoint #s ».
    ///
    /// Étape 3 :
    /// - un message : « [#salon] pseudo: texte » à tous les AUTRES clients du salon ;
    /// - `/msg p texte` : « (privé) pseudo: texte » à p, ou « ! personne ne s'appelle p » ;
    /// - `/quit` : le client s'en va, les autres du salon reçoivent « * pseudo est parti ».
    ///
    /// Les envois sont triés par numéro de client.
    pub fn traiter(&mut self, client: ClientId, ligne: &str) -> Vec<Envoi> {
        todo!("étapes 2 et 3")
    }
}
