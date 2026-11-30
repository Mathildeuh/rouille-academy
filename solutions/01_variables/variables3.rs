// 🦀 variables3 — Le shadowing (solution)

fn doubler(texte: &str) -> i32 {
    let n = texte;
    let n: i32 = n.parse().expect("ce n'est pas un nombre");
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
