// 🦀 canaux1 — Communiquer par canaux (mpsc)
//
// « Ne communiquez pas en partageant la mémoire ; partagez la mémoire en
// communiquant. » Un canal `mpsc::channel()` renvoie (émetteur, récepteur).
// Il peut y avoir plusieurs émetteurs : on les obtient avec `tx.clone()`.
//
// Trois ouvriers envoient chacun un message. Mais `tx` est déplacé dans le
// premier thread… Clone l'émetteur pour chaque ouvrier.

use std::sync::mpsc;
use std::thread;

fn ouvriers() -> Vec<String> {
    let (tx, rx) = mpsc::channel();
    for id in 1..=3 {
        thread::spawn(move || {
            tx.send(format!("ouvrier {id} : terminé")).unwrap();
        });
    }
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
