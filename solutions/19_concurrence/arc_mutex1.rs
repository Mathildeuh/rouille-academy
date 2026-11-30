// 🦀 arc_mutex1 — Arc<Mutex<T>> (solution)

use std::sync::{Arc, Mutex};
use std::thread;

fn compteur_partage() -> u32 {
    let compteur = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        let c = Arc::clone(&compteur);
        handles.push(thread::spawn(move || {
            for _ in 0..100 {
                *c.lock().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    *compteur.lock().unwrap()
}

fn main() {
    println!("{}", compteur_partage());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mille() {
        assert_eq!(compteur_partage(), 1000);
    }
}
