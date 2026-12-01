//! 🔎 Projet ouvert : mini-grep
//!
//! Un petit `grep`, l'outil qui cherche un motif dans un texte, en 3 étapes :
//!
//!   1. chercher : les lignes qui contiennent le motif, avec leur numéro (durées de vie)
//!   2. les options : lire des arguments comme `-i -n motif` (enum d'erreurs, Result)
//!   3. le résultat : ce que la commande affiche, selon les options
//!
//! Pas de fichier ici : le texte est donné en entier. Le vrai programme, qui lit
//! les arguments de la ligne de commande et un fichier, est le bonus de la leçon.

/// Une ligne trouvée : son numéro (à partir de 1) et son texte, emprunté au texte d'origine.
pub type Ligne<'a> = (usize, &'a str);

// ---------------------------------------------------------------- étape 1

/// Les lignes de `texte` qui contiennent `motif`, numérotées à partir de 1.
/// Les lignes renvoyées EMPRUNTENT le texte : pas de copie.
pub fn chercher<'a>(motif: &str, texte: &'a str) -> Vec<Ligne<'a>> {
    todo!("étape 1")
}

/// Pareil, sans tenir compte des majuscules : « Rust » trouve « rust » et « RUST ».
/// La ligne renvoyée garde ses majuscules d'origine.
pub fn chercher_sans_casse<'a>(motif: &str, texte: &'a str) -> Vec<Ligne<'a>> {
    todo!("étape 1")
}

// ---------------------------------------------------------------- étape 2

#[derive(Debug, PartialEq, Default)]
pub struct Config {
    pub motif: String,
    /// -i : sans tenir compte des majuscules
    pub sans_casse: bool,
    /// -v : les lignes qui NE contiennent PAS le motif
    pub inverse: bool,
    /// -c : seulement le nombre de lignes
    pub compter: bool,
    /// -n : chaque ligne précédée de son numéro
    pub numeros: bool,
}

#[derive(Debug, PartialEq)]
pub enum ErreurConfig {
    /// Aucun motif dans les arguments.
    MotifManquant,
    /// Une option qui n'existe pas, par exemple `OptionInconnue("-x".into())`.
    OptionInconnue(String),
    /// Plus d'un argument qui n'est pas une option.
    TropDArguments,
}

impl Config {
    /// Lit des arguments comme `["-i", "-n", "rust"]`. Les options peuvent se regrouper :
    /// `-in` vaut `-i -n`. Le premier argument qui ne commence pas par `-` est le motif.
    pub fn depuis_args(args: &[&str]) -> Result<Config, ErreurConfig> {
        todo!("étape 2")
    }
}

// ---------------------------------------------------------------- étape 3

/// Ce que la commande affiche : les lignes retenues, une par ligne (séparées par "\n",
/// sans "\n" à la fin), précédées de « numéro: » avec -n. Avec -c, seulement leur nombre.
pub fn executer(config: &Config, texte: &str) -> String {
    todo!("étape 3")
}
