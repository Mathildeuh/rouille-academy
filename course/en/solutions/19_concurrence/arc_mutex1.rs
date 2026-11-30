// 🦀 arc_mutex1 — Sharing state between threads: Arc<Mutex<T>> (solution)

use std::sync::{Arc, Mutex};
use std::thread;

fn shared_counter() -> u32 {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..100 {
                *c.lock().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    *counter.lock().unwrap()
}

fn main() {
    println!("{}", shared_counter());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousand() {
        assert_eq!(shared_counter(), 1000);
    }
}
