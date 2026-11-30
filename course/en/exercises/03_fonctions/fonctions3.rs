// 🦀 fonctions3 — Everything is an expression
//
// A `{ ... }` block is an expression: it's worth its last line.
// So you can write:
//     let y = { let x = 3; x * 2 };   // y is 6
//
// Write the function `prix_ttc` (price incl. tax): it takes a price before tax (f64) and a
// VAT rate as a percentage (f64), and returns the price including tax, rounded to the cent.
// Example: prix_ttc(10.0, 20.0) == 12.0
// Hint: to round to the cent, (x * 100.0).round() / 100.0

// TODO: write the `prix_ttc` function here.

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
