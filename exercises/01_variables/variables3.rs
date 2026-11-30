// 🦀 variables3 — Le shadowing (masquage)
//
// On reçoit un nombre sous forme de texte et on veut le doubler.
// Astuce : on peut redéclarer une variable du même nom avec `let`,
// éventuellement avec un autre type. C'est le « shadowing ».
//
// Transforme `n` (un &str) en nombre avec `.parse()` avant de le multiplier.

fn doubler(texte: &str) -> i32 {
    let n = texte;
    // TODO : redéclare `n` ici pour qu'il devienne un i32.
    n * 2
}

fn main() {
    println!("{}", doubler("21"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_un_texte() {
        assert_eq!(doubler("21"), 42);
        assert_eq!(doubler("-5"), -10);
    }
}
