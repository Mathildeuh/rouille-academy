use calculatrice::{evaluate, CalcError};

#[test]
fn division_by_zero() {
    assert_eq!(evaluate("1 / 0"), Err(CalcError::DivisionByZero));
    assert_eq!(evaluate("5 / (2 - 2)"), Err(CalcError::DivisionByZero));
}

#[test]
fn missing_parens() {
    assert_eq!(evaluate("(1 + 2"), Err(CalcError::MissingParen));
}

#[test]
fn invalid_expressions() {
    assert_eq!(evaluate("1 +"), Err(CalcError::InvalidExpression));
    assert_eq!(evaluate("1 2"), Err(CalcError::InvalidExpression));
    assert_eq!(evaluate(""), Err(CalcError::InvalidExpression));
    assert_eq!(evaluate("2 )"), Err(CalcError::InvalidExpression));
    assert_eq!(evaluate("a + 1"), Err(CalcError::UnknownChar('a')));
}

#[test]
fn messages() {
    assert_eq!(CalcError::UnknownChar('$').to_string(), "unknown character: '$'");
    assert_eq!(CalcError::InvalidExpression.to_string(), "invalid expression");
    assert_eq!(CalcError::MissingParen.to_string(), "missing closing parenthesis");
    assert_eq!(CalcError::DivisionByZero.to_string(), "division by zero");
}
