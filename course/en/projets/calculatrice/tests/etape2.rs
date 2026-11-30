use calculatrice::evaluate;

fn ok(expr: &str) -> f64 {
    evaluate(expr).unwrap_or_else(|e| panic!("`{expr}` should be valid, error: {e:?}"))
}

#[test]
fn simple_operations() {
    assert_eq!(ok("1 + 2"), 3.0);
    assert_eq!(ok("7 - 10"), -3.0);
    assert_eq!(ok("10 / 4"), 2.5);
    assert_eq!(ok("42"), 42.0);
}

#[test]
fn priorities() {
    assert_eq!(ok("2 * 3 + 4"), 10.0);
    assert_eq!(ok("2 + 3 * 4"), 14.0);
    assert_eq!(ok("8 - 2 - 1"), 5.0);
    assert_eq!(ok("16 / 4 / 2"), 2.0);
}

#[test]
fn parens() {
    assert_eq!(ok("(2 + 3) * 4"), 20.0);
    assert_eq!(ok("2 * (3 + (4 - 1)) * 2"), 24.0);
}

#[test]
fn unary_minus() {
    assert_eq!(ok("-3 + 5"), 2.0);
    assert_eq!(ok("2 * -(1 + 1)"), -4.0);
    assert_eq!(ok("--4"), 4.0);
}
