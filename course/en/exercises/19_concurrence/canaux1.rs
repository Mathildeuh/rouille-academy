// 🦀 canaux1 — Talking through channels (mpsc)
//
// "Do not communicate by sharing memory; instead, share memory by
// communicating." A `mpsc::channel()` returns (sender, receiver).
// There can be several senders: you get them with `tx.clone()`.
//
// Three workers each send a message. But `tx` is moved into the
// first thread… Clone the sender for each worker.

use std::sync::mpsc;
use std::thread;

fn workers() -> Vec<String> {
    let (tx, rx) = mpsc::channel();
    for id in 1..=3 {
        thread::spawn(move || {
            tx.send(format!("worker {id}: done")).unwrap();
        });
    }
    let mut messages: Vec<String> = rx.iter().take(3).collect();
    messages.sort();
    messages
}

fn main() {
    for m in workers() {
        println!("{m}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_messages() {
        assert_eq!(
            workers(),
            vec!["worker 1: done", "worker 2: done", "worker 3: done"]
        );
    }
}
