//! ✅ Mini-project: the task manager
//!
//! A real little to-do list library, in 3 steps:
//!
//!   1. add, complete, delete tasks (structs, Vec, Result)
//!   2. sort, filter, search (iterators, closures, Ord)
//!   3. save / reload from text (String, parse, errors)
//!
//! The tests are in `tests/`. Replace the `todo!()`s step by step.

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

    // ------------------------------------------------------------ step 1

    /// Adds a task (not done) and returns its id.
    /// Ids start at 1 and are never reused.
    pub fn ajouter(&mut self, titre: &str, priorite: Priorite) -> u32 {
        todo!("étape 1")
    }

    /// Gets a task by its id.
    pub fn get(&self, id: u32) -> Option<&Tache> {
        todo!("étape 1")
    }

    /// Marks a task as done.
    /// Errors: Introuvable if the id doesn't exist, DejaFaite if it's already done.
    pub fn terminer(&mut self, id: u32) -> Result<(), TacheErreur> {
        todo!("étape 1")
    }

    /// Deletes a task and returns it.
    pub fn supprimer(&mut self, id: u32) -> Result<Tache, TacheErreur> {
        todo!("étape 1")
    }

    /// The tasks not done yet, in the order they were added.
    pub fn restantes(&self) -> Vec<&Tache> {
        todo!("étape 1")
    }

    // ------------------------------------------------------------ step 2

    /// All the tasks not done, from highest to lowest
    /// priority; at equal priority, by ascending id.
    pub fn par_priorite(&self) -> Vec<&Tache> {
        todo!("étape 2")
    }

    /// The tasks whose title contains `mot` (word), ignoring case.
    pub fn rechercher(&self, mot: &str) -> Vec<&Tache> {
        todo!("étape 2")
    }

    /// (number of tasks done, total number)
    pub fn stats(&self) -> (usize, usize) {
        todo!("étape 2")
    }

    // ------------------------------------------------------------ step 3

    /// One line per task, in the format `id|fait|priorite|titre` (id|done|priority|title):
    ///     1|x|haute|Acheter du pain
    ///     2| |basse|Apprendre Rust
    /// (`x` if done, a space otherwise; priority in lowercase: basse, normale, haute.)
    pub fn vers_texte(&self) -> String {
        todo!("étape 3")
    }

    /// The reverse of `vers_texte`. Empty lines are ignored.
    /// On a malformed line: Err(LigneInvalide(line number, starting from 1)).
    /// The next id must be (largest id) + 1.
    pub fn depuis_texte(texte: &str) -> Result<ListeTaches, TacheErreur> {
        todo!("étape 3")
    }
}
