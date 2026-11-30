//! ✅ Mini-projet : le gestionnaire de tâches (solution)

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priorite {
    Basse,
    Normale,
    Haute,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tache {
    pub id: u32,
    pub titre: String,
    pub priorite: Priorite,
    pub faite: bool,
}

#[derive(Debug, PartialEq)]
pub enum TacheErreur {
    Introuvable(u32),
    DejaFaite(u32),
    LigneInvalide(usize),
}

impl fmt::Display for TacheErreur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TacheErreur::Introuvable(id) => write!(f, "tâche {id} introuvable"),
            TacheErreur::DejaFaite(id) => write!(f, "tâche {id} déjà terminée"),
            TacheErreur::LigneInvalide(n) => write!(f, "ligne {n} invalide"),
        }
    }
}

#[derive(Debug, Default)]
pub struct ListeTaches {
    taches: Vec<Tache>,
    prochain_id: u32,
}

impl ListeTaches {
    pub fn nouvelle() -> Self {
        ListeTaches { taches: Vec::new(), prochain_id: 1 }
    }

    pub fn ajouter(&mut self, titre: &str, priorite: Priorite) -> u32 {
        let id = self.prochain_id;
        self.prochain_id += 1;
        self.taches.push(Tache { id, titre: titre.to_string(), priorite, faite: false });
        id
    }

    pub fn get(&self, id: u32) -> Option<&Tache> {
        self.taches.iter().find(|t| t.id == id)
    }

    pub fn terminer(&mut self, id: u32) -> Result<(), TacheErreur> {
        let t = self.taches.iter_mut().find(|t| t.id == id).ok_or(TacheErreur::Introuvable(id))?;
        if t.faite {
            return Err(TacheErreur::DejaFaite(id));
        }
        t.faite = true;
        Ok(())
    }

    pub fn supprimer(&mut self, id: u32) -> Result<Tache, TacheErreur> {
        let pos = self.taches.iter().position(|t| t.id == id).ok_or(TacheErreur::Introuvable(id))?;
        Ok(self.taches.remove(pos))
    }

    pub fn restantes(&self) -> Vec<&Tache> {
        self.taches.iter().filter(|t| !t.faite).collect()
    }

    pub fn par_priorite(&self) -> Vec<&Tache> {
        let mut v = self.restantes();
        v.sort_by(|a, b| b.priorite.cmp(&a.priorite).then(a.id.cmp(&b.id)));
        v
    }

    pub fn rechercher(&self, mot: &str) -> Vec<&Tache> {
        let mot = mot.to_lowercase();
        self.taches.iter().filter(|t| t.titre.to_lowercase().contains(&mot)).collect()
    }

    pub fn stats(&self) -> (usize, usize) {
        (self.taches.iter().filter(|t| t.faite).count(), self.taches.len())
    }

    pub fn vers_texte(&self) -> String {
        let mut s = String::new();
        for t in &self.taches {
            let p = match t.priorite {
                Priorite::Basse => "basse",
                Priorite::Normale => "normale",
                Priorite::Haute => "haute",
            };
            s.push_str(&format!("{}|{}|{}|{}\n", t.id, if t.faite { "x" } else { " " }, p, t.titre));
        }
        s
    }

    pub fn depuis_texte(texte: &str) -> Result<ListeTaches, TacheErreur> {
        let mut l = ListeTaches::nouvelle();
        for (i, ligne) in texte.lines().enumerate() {
            if ligne.trim().is_empty() {
                continue;
            }
            let err = TacheErreur::LigneInvalide(i + 1);
            let mut parts = ligne.splitn(4, '|');
            let (Some(id), Some(fait), Some(prio), Some(titre)) = (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                return Err(err);
            };
            let id: u32 = id.parse().map_err(|_| TacheErreur::LigneInvalide(i + 1))?;
            let faite = match fait {
                "x" => true,
                " " => false,
                _ => return Err(err),
            };
            let priorite = match prio {
                "basse" => Priorite::Basse,
                "normale" => Priorite::Normale,
                "haute" => Priorite::Haute,
                _ => return Err(err),
            };
            l.taches.push(Tache { id, titre: titre.to_string(), priorite, faite });
            l.prochain_id = l.prochain_id.max(id + 1);
        }
        Ok(l)
    }
}
