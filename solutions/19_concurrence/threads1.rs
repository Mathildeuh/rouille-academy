// 🦀 threads1 — Lancer des threads (solution)

use std::thread;

fn somme_parallele() -> u64 {
    let mut handles = Vec::new();
    for i in 0..4u64 {
        let debut = i * 1000 + 1;
        let handle = thread::spawn(move || (debut..debut + 1000).sum::<u64>());
        handles.push(handle);
    }
    let mut total = 0;
    for h in handles {
        total += h.join().expect("le thread a paniqué");
    }
    total
}

fn main() {
    println!("{}", somme_parallele());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn somme_de_1_a_4000() {
        assert_eq!(somme_parallele(), 4000 * 4001 / 2);
    }
}
