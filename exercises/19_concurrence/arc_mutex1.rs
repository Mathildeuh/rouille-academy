// 🦀 arc_mutex1 — Partager un état entre threads : Arc<Mutex<T>>
//
// `Rc` et `RefCell` ne sont PAS sûrs entre threads : le compilateur refuse
// de les envoyer dans un autre thread (traits Send / Sync).
// Leurs équivalents « thread-safe » :
//   - `Arc<T>`   : comme Rc, mais avec un compteur atomique
//   - `Mutex<T>` : verrou ; `m.lock().unwrap()` donne un accès exclusif
//
// Remplace Rc/RefCell par Arc/Mutex pour que 10 threads incrémentent
// le même compteur.

use std::cell::RefCell;
use std::rc::Rc;
use std::thread;

fn compteur_partage() -> u32 {
    let compteur = Rc::new(RefCell::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        let c = Rc::clone(&compteur);
        handles.push(thread::spawn(move || {
            for _ in 0..100 {
                *c.borrow_mut() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let total = *compteur.borrow();
    total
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
