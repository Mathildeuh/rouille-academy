// 🦀 fonctions3 — Tout est expression (solution)

fn prix_ttc(ht: f64, tva: f64) -> f64 {
    let ttc = ht * (1.0 + tva / 100.0);
    (ttc * 100.0).round() / 100.0
}

fn main() {
    println!("{}", prix_ttc(19.99, 5.5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calcul_ttc() {
        assert_eq!(prix_ttc(10.0, 20.0), 12.0);
        assert_eq!(prix_ttc(19.99, 5.5), 21.09);
        assert_eq!(prix_ttc(0.0, 20.0), 0.0);
    }
}
