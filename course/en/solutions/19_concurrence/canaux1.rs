// 🦀 canaux1 — Talking through channels (mpsc) (solution)

use std::sync::mpsc;
use std::thread;

fn workers() -> Vec<String> {
    let (tx, rx) = mpsc::channel();
    for id in 1..=3 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(format!("worker {id}: done")).unwrap();
        });
    }
    drop(tx); // no sender left here: the receiver will know when everything is done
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
