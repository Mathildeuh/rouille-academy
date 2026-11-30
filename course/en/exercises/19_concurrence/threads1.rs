// 🦀 threads1 — Spawning threads
//
// `std::thread::spawn(closure)` runs the closure in a new thread and
// returns a `JoinHandle`. `handle.join()` waits for the thread to end and
// gets its return value.
//
// Each thread computes the sum of one piece of the work.
// Problem: the closure borrows `begin`, a local variable of the loop…
// The thread could live longer than it! (Hint: a keyword.)
// Then collect the results with join().

use std::thread;

fn parallel_sum() -> u64 {
    let mut handles = Vec::new();
    for i in 0..4u64 {
        let begin = i * 1000 + 1;
        let handle = thread::spawn(|| (begin..begin + 1000).sum::<u64>());
        handles.push(handle);
    }
    let mut total = 0;
    for h in handles {
        // TODO: add the thread's result to `total`
    }
    total
}

fn main() {
    println!("{}", parallel_sum());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_1_to_4000() {
        assert_eq!(parallel_sum(), 4000 * 4001 / 2);
    }
}
