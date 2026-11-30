// 🦀 types1 — Entiers et flottants (solution)

fn moyenne(a: u32, b: u32, c: u32) -> f64 {
    let somme = a + b + c;
    somme as f64 / 3.0
}

fn main() {
    println!("Moyenne : {:.2}", moyenne(12, 15, 17));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moyenne_de_trois() {
        assert_eq!(moyenne(10, 10, 10), 10.0);
        assert!((moyenne(12, 15, 17) - 14.666).abs() < 0.01);
    }
}
