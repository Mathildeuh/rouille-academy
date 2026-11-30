//! 🧮 Mini-projet : la calculatrice
//!
//! Tu vas écrire une vraie calculatrice qui comprend `2 * (3 + 4) - 1`.
//! Le projet avance en 3 étapes, chacune validée par ses tests
//! (dossier `tests/`) :
//!
//!   1. `tokeniser`  : découper le texte en jetons
//!   2. `evaluer`    : calculer en respectant les priorités
//!   3. les erreurs  : messages clairs pour chaque problème
//!
//! Remplace les `todo!()` au fur et à mesure. Lis la leçon du projet
//! (📖 dans VS Code) pour la méthode de « descente récursive ».

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Jeton {
    Nombre(f64),
    Plus,
    Moins,
    Fois,
    Divise,
    ParenG,
    ParenD,
}

#[derive(Debug, PartialEq)]
pub enum CalcErreur {
    CaractereInconnu(char),
    ExpressionInvalide,
    ParentheseManquante,
    DivisionParZero,
}

// ---------------------------------------------------------------- étape 1

/// Découpe une expression en jetons. Les espaces sont ignorés.
/// Un nombre est une suite de chiffres avec éventuellement un point : `3.14`.
///
/// Indice : parcours `expr.chars().peekable()`. Pour un chiffre, accumule
/// dans une String tant que `peek()` donne un chiffre ou un '.', puis parse.
pub fn tokeniser(expr: &str) -> Result<Vec<Jeton>, CalcErreur> {
    todo!("étape 1")
}

// ---------------------------------------------------------------- étape 2

/// Grammaire (du moins prioritaire au plus prioritaire) :
///
///   expression := terme   (('+' | '-') terme)*
///   terme      := facteur (('*' | '/') facteur)*
///   facteur    := Nombre | '-' facteur | '(' expression ')'
///
/// Chaque règle devient une méthode qui consomme des jetons.
struct Parseur {
    jetons: Vec<Jeton>,
    pos: usize,
}

impl Parseur {
    /// Le jeton courant, sans avancer.
    fn courant(&self) -> Option<&Jeton> {
        self.jetons.get(self.pos)
    }

    /// Avance d'un jeton et renvoie celui qu'on vient de passer.
    fn avancer(&mut self) -> Option<Jeton> {
        let j = self.jetons.get(self.pos).cloned();
        self.pos += 1;
        j
    }

    fn expression(&mut self) -> Result<f64, CalcErreur> {
        todo!("étape 2")
    }

    fn terme(&mut self) -> Result<f64, CalcErreur> {
        todo!("étape 2")
    }

    fn facteur(&mut self) -> Result<f64, CalcErreur> {
        todo!("étape 2")
    }
}

/// Évalue une expression complète.
/// N'oublie pas de vérifier qu'il ne reste aucun jeton à la fin !
pub fn evaluer(expr: &str) -> Result<f64, CalcErreur> {
    todo!("étape 2")
}

// ---------------------------------------------------------------- étape 3

impl fmt::Display for CalcErreur {
    /// Messages attendus :
    ///   CaractereInconnu('$') → "caractère inconnu : '$'"
    ///   ExpressionInvalide    → "expression invalide"
    ///   ParentheseManquante   → "parenthèse fermante manquante"
    ///   DivisionParZero       → "division par zéro"
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("étape 3")
    }
}
