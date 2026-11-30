// 🦀 threads1 — Spawning threads
//
// `std::thread::spawn(closure)` runs the closure in a new thread and
// returns a `JoinHandle`. `handle.join()` waits for the thread to end and
// gets its return value.
//
// Each thread computes the sum of one piece of the work.
// Problem: the closure borrows `debut` (start), a local variable of the loop…
// The thread could live longer than it! (Hint: a keyword.)
// Then collect the results with join().

use std::thread;

fn somme_parallele() -> u64 {
    let mut handles = Vec::new();
    for i in 0..4u64 {
        let debut = i * 1000 + 1;
        let handle = thread::spawn(|| (debut..debut + 1000).sum::<u64>());
        handles.push(handle);
    }
    let mut total = 0;
    for h in handles {
        // TODO: add the thread's result to `total`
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
