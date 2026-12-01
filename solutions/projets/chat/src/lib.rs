//! 💬 Projet ouvert : le serveur de chat (solution)

use std::collections::BTreeMap;

// ---------------------------------------------------------------- étape 1

#[derive(Debug, Clone, PartialEq)]
pub enum Commande {
    Pseudo(String),
    Rejoindre(String),
    Prive { a: String, texte: String },
    Quitter,
    Message(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ErreurCommande {
    Vide,
    Inconnue(String),
    ArgumentManquant(String),
    SalonInvalide(String),
}

pub fn analyser(ligne: &str) -> Result<Commande, ErreurCommande> {
    let ligne = ligne.trim();
    if ligne.is_empty() {
        return Err(ErreurCommande::Vide);
    }
    let Some(reste) = ligne.strip_prefix('/') else {
        return Ok(Commande::Message(ligne.to_string()));
    };
    let (nom, arg) = match reste.split_once(' ') {
        Some((n, a)) => (n, a.trim()),
        None => (reste, ""),
    };
    let manque = || ErreurCommande::ArgumentManquant(nom.to_string());
    match nom {
        "nick" => arg.split_whitespace().next().map(|p| Commande::Pseudo(p.to_string())).ok_or_else(manque),
        "join" => {
            let salon = arg.split_whitespace().next().ok_or_else(manque)?;
            if salon.len() > 1 && salon.starts_with('#') {
                Ok(Commande::Rejoindre(salon.to_string()))
            } else {
                Err(ErreurCommande::SalonInvalide(salon.to_string()))
            }
        }
        "msg" => match arg.split_once(' ') {
            Some((a, texte)) if !texte.trim().is_empty() => Ok(Commande::Prive { a: a.to_string(), texte: texte.trim().to_string() }),
            _ => Err(manque()),
        },
        "quit" => Ok(Commande::Quitter),
        autre => Err(ErreurCommande::Inconnue(autre.to_string())),
    }
}

// ---------------------------------------------------------------- étape 2

pub type ClientId = u32;

#[derive(Debug, Clone, PartialEq)]
pub struct Envoi {
    pub a: ClientId,
    pub texte: String,
}

fn envoi(a: ClientId, texte: impl Into<String>) -> Envoi {
    Envoi { a, texte: texte.into() }
}

struct Client {
    pseudo: String,
    salon: String,
}

pub struct Serveur {
    prochain: ClientId,
    clients: BTreeMap<ClientId, Client>,
}

impl Serveur {
    pub fn nouveau() -> Self {
        Serveur { prochain: 1, clients: BTreeMap::new() }
    }

    pub fn connecter(&mut self) -> ClientId {
        let id = self.prochain;
        self.prochain += 1;
        self.clients.insert(id, Client { pseudo: format!("invite{id}"), salon: "#accueil".to_string() });
        id
    }

    pub fn pseudo(&self, client: ClientId) -> Option<&str> {
        self.clients.get(&client).map(|c| c.pseudo.as_str())
    }

    pub fn salon(&self, client: ClientId) -> Option<&str> {
        self.clients.get(&client).map(|c| c.salon.as_str())
    }

    pub fn membres(&self, salon: &str) -> Vec<String> {
        let mut v: Vec<String> = self.clients.values().filter(|c| c.salon == salon).map(|c| c.pseudo.clone()).collect();
        v.sort();
        v
    }

    pub fn traiter(&mut self, client: ClientId, ligne: &str) -> Vec<Envoi> {
        if !self.clients.contains_key(&client) {
            return vec![];
        }
        let commande = match analyser(ligne) {
            Ok(c) => c,
            Err(ErreurCommande::Vide) => return vec![],
            Err(ErreurCommande::Inconnue(n)) => return vec![envoi(client, format!("! commande inconnue : /{n}"))],
            Err(ErreurCommande::ArgumentManquant(n)) => return vec![envoi(client, format!("! il manque un argument à /{n}"))],
            Err(ErreurCommande::SalonInvalide(s)) => return vec![envoi(client, format!("! salon invalide : {s}"))],
        };
        match commande {
            Commande::Pseudo(p) => {
                if self.clients.iter().any(|(id, c)| *id != client && c.pseudo == p) {
                    return vec![envoi(client, format!("! pseudo déjà pris : {p}"))];
                }
                self.clients.get_mut(&client).unwrap().pseudo = p.clone();
                vec![envoi(client, format!("* tu t'appelles maintenant {p}"))]
            }
            Commande::Rejoindre(s) => {
                self.clients.get_mut(&client).unwrap().salon = s.clone();
                vec![envoi(client, format!("* tu as rejoint {s}"))]
            }
            // ------------------------------------------------ étape 3
            Commande::Message(texte) => {
                let moi = &self.clients[&client];
                let ligne = format!("[{}] {}: {}", moi.salon, moi.pseudo, texte);
                self.clients
                    .iter()
                    .filter(|(id, c)| **id != client && c.salon == moi.salon)
                    .map(|(id, _)| envoi(*id, ligne.clone()))
                    .collect()
            }
            Commande::Prive { a, texte } => {
                let moi = self.clients[&client].pseudo.clone();
                match self.clients.iter().find(|(_, c)| c.pseudo == a) {
                    Some((id, _)) => vec![envoi(*id, format!("(privé) {moi}: {texte}"))],
                    None => vec![envoi(client, format!("! personne ne s'appelle {a}"))],
                }
            }
            Commande::Quitter => {
                let parti = self.clients.remove(&client).unwrap();
                self.clients
                    .iter()
                    .filter(|(_, c)| c.salon == parti.salon)
                    .map(|(id, _)| envoi(*id, format!("* {} est parti", parti.pseudo)))
                    .collect()
            }
        }
    }
}

impl Default for Serveur {
    fn default() -> Self {
        Serveur::nouveau()
    }
}
