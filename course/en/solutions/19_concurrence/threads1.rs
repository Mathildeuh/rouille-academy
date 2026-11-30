// 🦀 threads1 — Spawning threads (solution)

use std::thread;

fn parallel_sum() -> u64 {
    let mut handles = Vec::new();
    for i in 0..4u64 {
        let begin = i * 1000 + 1;
        let handle = thread::spawn(move || (begin..begin + 1000).sum::<u64>());
        handles.push(handle);
    }
    let mut total = 0;
    for h in handles {
        total += h.join().expect("the thread panicked");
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
