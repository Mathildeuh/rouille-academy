use calculatrice::{evaluer, CalcErreur};

#[test]
fn division_par_zero() {
    assert_eq!(evaluer("1 / 0"), Err(CalcErreur::DivisionParZero));
    assert_eq!(evaluer("5 / (2 - 2)"), Err(CalcErreur::DivisionParZero));
}

#[test]
fn parentheses_manquantes() {
    assert_eq!(evaluer("(1 + 2"), Err(CalcErreur::ParentheseManquante));
}

#[test]
fn expressions_invalides() {
    assert_eq!(evaluer("1 +"), Err(CalcErreur::ExpressionInvalide));
    assert_eq!(evaluer("1 2"), Err(CalcErreur::ExpressionInvalide));
    assert_eq!(evaluer(""), Err(CalcErreur::ExpressionInvalide));
    assert_eq!(evaluer("2 )"), Err(CalcErreur::ExpressionInvalide));
    assert_eq!(evaluer("a + 1"), Err(CalcErreur::CaractereInconnu('a')));
}

#[test]
fn messages() {
    assert_eq!(CalcErreur::CaractereInconnu('$').to_string(), "caractère inconnu : '$'");
    assert_eq!(CalcErreur::ExpressionInvalide.to_string(), "expression invalide");
    assert_eq!(CalcErreur::ParentheseManquante.to_string(), "parenthèse fermante manquante");
    assert_eq!(CalcErreur::DivisionParZero.to_string(), "division par zéro");
}
