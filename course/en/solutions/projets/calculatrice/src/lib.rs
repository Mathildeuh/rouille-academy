//! 🧮 Mini-project: the calculator (solution)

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

pub fn tokenize(expr: &str) -> Result<Vec<Token>, CalcError> {
    let mut tokens = Vec::new();
    let mut chars = expr.chars().peekable();
    while let Some(&c) = chars.peek() {
        match c {
            ' ' | '\t' => {
                chars.next();
            }
            '0'..='9' | '.' => {
                let mut number = String::new();
                while let Some(&d) = chars.peek() {
                    if d.is_ascii_digit() || d == '.' {
                        number.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let v = number.parse().map_err(|_| CalcError::InvalidExpression)?;
                tokens.push(Token::Number(v));
            }
            _ => {
                let j = match c {
                    '+' => Token::Plus,
                    '-' => Token::Minus,
                    '*' => Token::Times,
                    '/' => Token::Divide,
                    '(' => Token::LParen,
                    ')' => Token::RParen,
                    other => return Err(CalcError::UnknownChar(other)),
                };
                tokens.push(j);
                chars.next();
            }
        }
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn running(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) -> Option<Token> {
        let j = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        j
    }

    fn expression(&mut self) -> Result<f64, CalcError> {
        let mut value = self.term()?;
        loop {
            match self.running() {
                Some(Token::Plus) => {
                    self.advance();
                    value += self.term()?;
                }
                Some(Token::Minus) => {
                    self.advance();
                    value -= self.term()?;
                }
                _ => return Ok(value),
            }
        }
    }

    fn term(&mut self) -> Result<f64, CalcError> {
        let mut value = self.factor()?;
        loop {
            match self.running() {
                Some(Token::Times) => {
                    self.advance();
                    value *= self.factor()?;
                }
                Some(Token::Divide) => {
                    self.advance();
                    let d = self.factor()?;
                    if d == 0.0 {
                        return Err(CalcError::DivisionByZero);
                    }
                    value /= d;
                }
                _ => return Ok(value),
            }
        }
    }

    fn factor(&mut self) -> Result<f64, CalcError> {
        match self.advance() {
            Some(Token::Number(n)) => Ok(n),
            Some(Token::Minus) => Ok(-self.factor()?),
            Some(Token::LParen) => {
                let v = self.expression()?;
                match self.advance() {
                    Some(Token::RParen) => Ok(v),
                    _ => Err(CalcError::MissingParen),
                }
            }
            _ => Err(CalcError::InvalidExpression),
        }
    }
}

pub fn evaluate(expr: &str) -> Result<f64, CalcError> {
    let tokens = tokenize(expr)?;
    let mut p = Parser { tokens, pos: 0 };
    let v = p.expression()?;
    if p.running().is_some() {
        return Err(CalcError::InvalidExpression);
    }
    Ok(v)
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::UnknownChar(c) => write!(f, "unknown character: '{c}'"),
            CalcError::InvalidExpression => write!(f, "invalid expression"),
            CalcError::MissingParen => write!(f, "missing closing parenthesis"),
            CalcError::DivisionByZero => write!(f, "division by zero"),
        }
    }
}
