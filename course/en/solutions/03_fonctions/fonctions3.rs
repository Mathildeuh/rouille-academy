// 🦀 fonctions3 — Everything is an expression (solution)

fn price_with_tax(net: f64, vat: f64) -> f64 {
    let with_tax = net * (1.0 + vat / 100.0);
    (with_tax * 100.0).round() / 100.0
}

fn main() {
    println!("{}", price_with_tax(19.99, 5.5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_tax_calc() {
        assert_eq!(price_with_tax(10.0, 20.0), 12.0);
        assert_eq!(price_with_tax(19.99, 5.5), 21.09);
        assert_eq!(price_with_tax(0.0, 20.0), 0.0);
    }
}
