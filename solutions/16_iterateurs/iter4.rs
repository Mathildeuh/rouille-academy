// 🦀 iter4 — Créer son propre itérateur (solution)

struct Fibonacci {
    actuel: u64,
    suivant: u64,
}

fn fibonacci() -> Fibonacci {
    Fibonacci { actuel: 0, suivant: 1 }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let valeur = self.actuel;
        self.actuel = self.suivant;
        self.suivant += valeur;
        Some(valeur)
    }
}

fn main() {
    let dix: Vec<u64> = fibonacci().take(10).collect();
    println!("{dix:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premiers() {
        let v: Vec<u64> = fibonacci().take(8).collect();
        assert_eq!(v, vec![0, 1, 1, 2, 3, 5, 8, 13]);
    }

    #[test]
    fn gratuit() {
        let s: u64 = fibonacci().take_while(|&x| x < 100).filter(|x| x % 2 == 0).sum();
        assert_eq!(s, 44);
    }
}
