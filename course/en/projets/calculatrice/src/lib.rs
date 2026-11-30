//! 🧮 Mini-project: the calculator
//!
//! You're going to write a real calculator that understands `2 * (3 + 4) - 1`.
//! The project moves forward in 3 steps, each one checked by its tests
//! (`tests/` folder):
//!
//!   1. `tokenize`  : cut the text into tokens
//!   2. `evaluate`    : compute while respecting precedence
//!   3. errors       : clear messages for each problem
//!
//! Replace the `todo!()`s as you go. Read the project's lesson
//! (📖 in VS Code) for the "recursive descent" method.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Number(f64),
    Plus,
    Minus,
    Times,
    Divide,
    LParen,
    RParen,
}

#[derive(Debug, PartialEq)]
pub enum CalcError {
    UnknownChar(char),
    InvalidExpression,
    MissingParen,
    DivisionByZero,
}

// ---------------------------------------------------------------- step 1

/// Cuts an expression into tokens. Spaces are ignored.
/// A number is a run of digits, possibly with a point: `3.14`.
///
/// Hint: go through `expr.chars().peekable()`. For a digit, build up
/// a String while `peek()` gives a digit or a '.', then parse.
pub fn tokenize(expr: &str) -> Result<Vec<Token>, CalcError> {
    todo!("step 1")
}

// ---------------------------------------------------------------- step 2

/// Grammar (from lowest to highest precedence):
///
///   expression := term   (('+' | '-') term)*
///   term      := factor (('*' | '/') factor)*
///   factor    := Number | '-' factor | '(' expression ')'
///
/// Each rule becomes a method that consumes tokens.
struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    /// The current token, without moving forward.
    fn running(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    /// Moves forward one token and returns the one just passed.
    fn advance(&mut self) -> Option<Token> {
        let j = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        j
    }

    fn expression(&mut self) -> Result<f64, CalcError> {
        todo!("step 2")
    }

    fn term(&mut self) -> Result<f64, CalcError> {
        todo!("step 2")
    }

    fn factor(&mut self) -> Result<f64, CalcError> {
        todo!("step 2")
    }
}

/// Evaluates a complete expression.
/// Don't forget to check that no token is left at the end!
pub fn evaluate(expr: &str) -> Result<f64, CalcError> {
    todo!("step 2")
}

// ---------------------------------------------------------------- step 3

impl fmt::Display for CalcError {
    /// Expected messages (the tests check them):
    ///   UnknownChar('$') → "unknown character: '$'"
    ///   InvalidExpression    → "invalid expression"
    ///   MissingParen   → "missing closing parenthesis"
    ///   DivisionByZero       → "division by zero"
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("step 3")
    }
}
