//! ✅ Mini-projet : le gestionnaire de tâches
//!
//! Une vraie petite bibliothèque de « todo list », en 3 étapes :
//!
//!   1. ajouter, terminer, supprimer des tâches (structs, Vec, Result)
//!   2. trier, filtrer, rechercher (itérateurs, closures, Ord)
//!   3. sauvegarder / recharger depuis du texte (String, parse, erreurs)
//!
//! Les tests sont dans `tests/`. Remplace les `todo!()` étape par étape.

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

    // ------------------------------------------------------------ étape 1

    /// Ajoute une tâche (non faite) et renvoie son identifiant.
    /// Les identifiants commencent à 1 et ne sont jamais réutilisés.
    pub fn ajouter(&mut self, titre: &str, priorite: Priorite) -> u32 {
        todo!("étape 1")
    }

    /// Accès à une tâche par son id.
    pub fn get(&self, id: u32) -> Option<&Tache> {
        todo!("étape 1")
    }

    /// Marque une tâche comme faite.
    /// Erreurs : Introuvable si l'id n'existe pas, DejaFaite si elle l'est déjà.
    pub fn terminer(&mut self, id: u32) -> Result<(), TacheErreur> {
        todo!("étape 1")
    }

    /// Supprime une tâche et la renvoie.
    pub fn supprimer(&mut self, id: u32) -> Result<Tache, TacheErreur> {
        todo!("étape 1")
    }

    /// Les tâches pas encore faites, dans l'ordre d'ajout.
    pub fn restantes(&self) -> Vec<&Tache> {
        todo!("étape 1")
    }

    // ------------------------------------------------------------ étape 2

    /// Toutes les tâches non faites, de la plus prioritaire à la moins
    /// prioritaire ; à priorité égale, par id croissant.
    pub fn par_priorite(&self) -> Vec<&Tache> {
        todo!("étape 2")
    }

    /// Les tâches dont le titre contient `mot` (sans tenir compte de la casse).
    pub fn rechercher(&self, mot: &str) -> Vec<&Tache> {
        todo!("étape 2")
    }

    /// (nombre de tâches faites, nombre total)
    pub fn stats(&self) -> (usize, usize) {
        todo!("étape 2")
    }

    // ------------------------------------------------------------ étape 3

    /// Une ligne par tâche, au format `id|fait|priorite|titre` :
    ///     1|x|haute|Acheter du pain
    ///     2| |basse|Apprendre Rust
    /// (`x` si faite, une espace sinon ; priorité en minuscules.)
    pub fn vers_texte(&self) -> String {
        todo!("étape 3")
    }

    /// L'inverse de `vers_texte`. Les lignes vides sont ignorées.
    /// En cas de ligne mal formée : Err(LigneInvalide(numéro de ligne, à partir de 1)).
    /// Le prochain id doit être (plus grand id) + 1.
    pub fn depuis_texte(texte: &str) -> Result<ListeTaches, TacheErreur> {
        todo!("étape 3")
    }
}
