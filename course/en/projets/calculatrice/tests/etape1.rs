use calculatrice::CalcError;
use calculatrice::Token::*;
use calculatrice::tokenize;

#[test]
fn numbers_and_operators() {
    assert_eq!(tokenize("1 + 2").unwrap(), vec![Number(1.0), Plus, Number(2.0)]);
}

#[test]
fn decimals_and_parens() {
    assert_eq!(
        tokenize("(3.5*2)-1/4").unwrap(),
        vec![LParen, Number(3.5), Times, Number(2.0), RParen, Minus, Number(1.0), Divide, Number(4.0)]
    );
}

#[test]
fn spaces_and_empty() {
    assert_eq!(tokenize("   42   ").unwrap(), vec![Number(42.0)]);
    assert!(tokenize("").unwrap().is_empty());
}

#[test]
fn unknown_char() {
    assert_eq!(tokenize("2 $ 3"), Err(CalcError::UnknownChar('$')));
}
