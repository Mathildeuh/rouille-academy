//! 🧮 Mini-projet : la calculatrice (solution)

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

pub fn tokeniser(expr: &str) -> Result<Vec<Jeton>, CalcErreur> {
    let mut jetons = Vec::new();
    let mut chars = expr.chars().peekable();
    while let Some(&c) = chars.peek() {
        match c {
            ' ' | '\t' => {
                chars.next();
            }
            '0'..='9' | '.' => {
                let mut nombre = String::new();
                while let Some(&d) = chars.peek() {
                    if d.is_ascii_digit() || d == '.' {
                        nombre.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let v = nombre.parse().map_err(|_| CalcErreur::ExpressionInvalide)?;
                jetons.push(Jeton::Nombre(v));
            }
            _ => {
                let j = match c {
                    '+' => Jeton::Plus,
                    '-' => Jeton::Moins,
                    '*' => Jeton::Fois,
                    '/' => Jeton::Divise,
                    '(' => Jeton::ParenG,
                    ')' => Jeton::ParenD,
                    autre => return Err(CalcErreur::CaractereInconnu(autre)),
                };
                jetons.push(j);
                chars.next();
            }
        }
    }
    Ok(jetons)
}

struct Parseur {
    jetons: Vec<Jeton>,
    pos: usize,
}

impl Parseur {
    fn courant(&self) -> Option<&Jeton> {
        self.jetons.get(self.pos)
    }

    fn avancer(&mut self) -> Option<Jeton> {
        let j = self.jetons.get(self.pos).cloned();
        self.pos += 1;
        j
    }

    fn expression(&mut self) -> Result<f64, CalcErreur> {
        let mut valeur = self.terme()?;
        loop {
            match self.courant() {
                Some(Jeton::Plus) => {
                    self.avancer();
                    valeur += self.terme()?;
                }
                Some(Jeton::Moins) => {
                    self.avancer();
                    valeur -= self.terme()?;
                }
                _ => return Ok(valeur),
            }
        }
    }

    fn terme(&mut self) -> Result<f64, CalcErreur> {
        let mut valeur = self.facteur()?;
        loop {
            match self.courant() {
                Some(Jeton::Fois) => {
                    self.avancer();
                    valeur *= self.facteur()?;
                }
                Some(Jeton::Divise) => {
                    self.avancer();
                    let d = self.facteur()?;
                    if d == 0.0 {
                        return Err(CalcErreur::DivisionParZero);
                    }
                    valeur /= d;
                }
                _ => return Ok(valeur),
            }
        }
    }

    fn facteur(&mut self) -> Result<f64, CalcErreur> {
        match self.avancer() {
            Some(Jeton::Nombre(n)) => Ok(n),
            Some(Jeton::Moins) => Ok(-self.facteur()?),
            Some(Jeton::ParenG) => {
                let v = self.expression()?;
                match self.avancer() {
                    Some(Jeton::ParenD) => Ok(v),
                    _ => Err(CalcErreur::ParentheseManquante),
                }
            }
            _ => Err(CalcErreur::ExpressionInvalide),
        }
    }
}

pub fn evaluer(expr: &str) -> Result<f64, CalcErreur> {
    let jetons = tokeniser(expr)?;
    let mut p = Parseur { jetons, pos: 0 };
    let v = p.expression()?;
    if p.courant().is_some() {
        return Err(CalcErreur::ExpressionInvalide);
    }
    Ok(v)
}

impl fmt::Display for CalcErreur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcErreur::CaractereInconnu(c) => write!(f, "caractère inconnu : '{c}'"),
            CalcErreur::ExpressionInvalide => write!(f, "expression invalide"),
            CalcErreur::ParentheseManquante => write!(f, "parenthèse fermante manquante"),
            CalcErreur::DivisionParZero => write!(f, "division par zéro"),
        }
    }
}
