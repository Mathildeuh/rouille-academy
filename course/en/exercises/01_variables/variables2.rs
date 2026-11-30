// 🦀 variables2 — Mutability
//
// By default, a Rust variable is IMMUTABLE: it can't be changed.
// Yet this counter wants to change value… Fix the declaration.

fn compter_jusqua_trois() -> u32 {
    let compteur = 0;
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
