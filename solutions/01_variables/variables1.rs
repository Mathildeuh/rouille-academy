// 🦀 variables1 — Déclarer une variable (solution)

fn la_reponse() -> i32 {
    let x = 40;
    x + 2
}

fn main() {
    println!("La réponse est {}", la_reponse());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renvoie_42() {
        assert_eq!(la_reponse(), 42);
    }
}
