// 🦀 boucles1 — La boucle for (solution)

fn somme_jusqua(n: u32) -> u32 {
    let mut total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}

fn main() {
    println!("{}", somme_jusqua(100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sommes() {
        assert_eq!(somme_jusqua(1), 1);
        assert_eq!(somme_jusqua(4), 10);
        assert_eq!(somme_jusqua(100), 5050);
        assert_eq!(somme_jusqua(0), 0);
    }
}
