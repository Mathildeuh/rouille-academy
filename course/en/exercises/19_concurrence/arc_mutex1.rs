// 🦀 arc_mutex1 — Sharing state between threads: Arc<Mutex<T>>
//
// `Rc` and `RefCell` are NOT safe across threads: the compiler refuses
// to send them to another thread (Send / Sync traits).
// Their thread-safe equivalents:
//   - `Arc<T>`   : like Rc, but with an atomic counter
//   - `Mutex<T>` : a lock; `m.lock().unwrap()` gives exclusive access
//
// Replace Rc/RefCell with Arc/Mutex so that 10 threads increment
// the same counter.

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
