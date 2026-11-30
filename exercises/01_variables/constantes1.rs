// 🦀 constantes1 — Les constantes
//
// Une constante se déclare avec `const`, en MAJUSCULES, et son type
// doit TOUJOURS être écrit explicitement. Il en manque un ici !

const SECONDES_PAR_MINUTE = 60;
const MINUTES_PAR_HEURE: u32 = 60;

fn secondes_dans(heures: u32) -> u32 {
    heures * MINUTES_PAR_HEURE * SECONDES_PAR_MINUTE
}

fn main() {
    println!("Une journée dure {} secondes", secondes_dans(24));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_heure() {
        assert_eq!(secondes_dans(1), 3600);
        assert_eq!(secondes_dans(24), 86_400);
    }
}
