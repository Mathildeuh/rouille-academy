// 🦀 iter4 — Créer son propre itérateur
//
// N'importe quel type devient un itérateur en implémentant le trait
// `Iterator` : il suffit de définir `type Item` et `fn next(&mut self)`.
// En retour, on obtient GRATUITEMENT map, filter, take, sum…
//
// Implémente `Iterator` pour `Fibonacci` : 0, 1, 1, 2, 3, 5, 8, 13…

struct Fibonacci {
    actuel: u64,
    suivant: u64,
}

fn fibonacci() -> Fibonacci {
    Fibonacci { actuel: 0, suivant: 1 }
}

// TODO : impl Iterator for Fibonacci { type Item = u64; fn next(...) }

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
        // La somme des Fibonacci pairs inférieurs à 100 : 0 + 2 + 8 + 34
        let s: u64 = fibonacci().take_while(|&x| x < 100).filter(|x| x % 2 == 0).sum();
        assert_eq!(s, 44);
    }
}
