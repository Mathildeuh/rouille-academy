use calculatrice::CalcErreur;
use calculatrice::Jeton::*;
use calculatrice::tokeniser;

#[test]
fn nombres_et_operateurs() {
    assert_eq!(tokeniser("1 + 2").unwrap(), vec![Nombre(1.0), Plus, Nombre(2.0)]);
}

#[test]
fn decimaux_et_parentheses() {
    assert_eq!(
        tokeniser("(3.5*2)-1/4").unwrap(),
        vec![ParenG, Nombre(3.5), Fois, Nombre(2.0), ParenD, Moins, Nombre(1.0), Divise, Nombre(4.0)]
    );
}

#[test]
fn espaces_et_vide() {
    assert_eq!(tokeniser("   42   ").unwrap(), vec![Nombre(42.0)]);
    assert!(tokeniser("").unwrap().is_empty());
}

#[test]
fn caractere_inconnu() {
    assert_eq!(tokeniser("2 $ 3"), Err(CalcErreur::CaractereInconnu('$')));
}
