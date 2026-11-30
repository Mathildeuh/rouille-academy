// 🦀 boucles2 — while (solution)

fn etapes_syracuse(depart: u64) -> u32 {
    let mut n = depart;
    let mut etapes = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        etapes += 1;
    }
    etapes
}

fn main() {
    println!("{}", etapes_syracuse(27));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syracuse() {
        assert_eq!(etapes_syracuse(1), 0);
        assert_eq!(etapes_syracuse(6), 8);
        assert_eq!(etapes_syracuse(27), 111);
    }
}
