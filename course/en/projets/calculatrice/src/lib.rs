//! 🧮 Mini-project: the calculator
//!
//! You're going to write a real calculator that understands `2 * (3 + 4) - 1`.
//! The project moves forward in 3 steps, each one checked by its tests
//! (`tests/` folder):
//!
//!   1. `tokeniser`  : cut the text into tokens (jetons)
//!   2. `evaluer`    : compute while respecting precedence
//!   3. errors       : clear messages for each problem
//!
//! Replace the `todo!()`s as you go. Read the project's lesson
//! (📖 in VS Code) for the "recursive descent" method.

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

// ---------------------------------------------------------------- step 1

/// Cuts an expression into tokens. Spaces are ignored.
/// A number is a run of digits, possibly with a point: `3.14`.
///
/// Hint: go through `expr.chars().peekable()`. For a digit, build up
/// a String while `peek()` gives a digit or a '.', then parse.
pub fn tokeniser(expr: &str) -> Result<Vec<Jeton>, CalcErreur> {
    todo!("étape 1")
}

// ---------------------------------------------------------------- step 2

/// Grammar (from lowest to highest precedence):
///
///   expression := terme   (('+' | '-') terme)*
///   terme      := facteur (('*' | '/') facteur)*
///   facteur    := Nombre | '-' facteur | '(' expression ')'
///
/// Each rule becomes a method that consumes tokens.
struct Parseur {
    jetons: Vec<Jeton>,
    pos: usize,
}

impl Parseur {
    /// The current token, without moving forward.
    fn courant(&self) -> Option<&Jeton> {
        self.jetons.get(self.pos)
    }

    /// Moves forward one token and returns the one just passed.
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

/// Evaluates a complete expression.
/// Don't forget to check that no token is left at the end!
pub fn evaluer(expr: &str) -> Result<f64, CalcErreur> {
    todo!("étape 2")
}

// ---------------------------------------------------------------- step 3

impl fmt::Display for CalcErreur {
    /// Expected messages (in French, the tests check them):
    ///   CaractereInconnu('$') → "caractère inconnu : '$'"
    ///   ExpressionInvalide    → "expression invalide"
    ///   ParentheseManquante   → "parenthèse fermante manquante"
    ///   DivisionParZero       → "division par zéro"
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("étape 3")
    }
}
