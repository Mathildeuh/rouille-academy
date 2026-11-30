// 🦀 variables2 — La mutabilité (solution)

fn compter_jusqua_trois() -> u32 {
    let mut compteur = 0;
    compteur += 1;
    compteur += 1;
    compteur += 1;
    compteur
}

fn main() {
    println!("{}", compter_jusqua_trois());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compte_trois_fois() {
        assert_eq!(compter_jusqua_trois(), 3);
    }
}
