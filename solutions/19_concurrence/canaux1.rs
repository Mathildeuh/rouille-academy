// 🦀 canaux1 — Communiquer par canaux (solution)

use std::sync::mpsc;
use std::thread;

fn ouvriers() -> Vec<String> {
    let (tx, rx) = mpsc::channel();
    for id in 1..=3 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(format!("ouvrier {id} : terminé")).unwrap();
        });
    }
    drop(tx); // plus d'émetteur ici : le récepteur saura quand tout est fini
    let mut messages: Vec<String> = rx.iter().take(3).collect();
    messages.sort();
    messages
}

fn main() {
    for m in ouvriers() {
        println!("{m}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trois_messages() {
        assert_eq!(
            ouvriers(),
            vec!["ouvrier 1 : terminé", "ouvrier 2 : terminé", "ouvrier 3 : terminé"]
        );
    }
}
