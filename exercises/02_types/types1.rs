// 🦀 types1 — Entiers et flottants
//
// Calcule la moyenne de trois notes entières.
// Problème : Rust ne mélange JAMAIS les types numériques automatiquement.
// Un u32 divisé par un f64, ça ne compile pas !
// Convertis explicitement avec `as` : `(x as f64)`.

fn moyenne(a: u32, b: u32, c: u32) -> f64 {
    let somme = a + b + c;
    somme / 3.0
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
