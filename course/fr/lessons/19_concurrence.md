# 🧵 La concurrence sans peur

Rust promet la « fearless concurrency » : les **data races** (deux threads qui modifient la même donnée en même temps) sont **détectées à la compilation**.

## Lancer des threads

```rust
use std::thread;

let handle = thread::spawn(|| {
    println!("depuis un autre thread !");
    42
});
let resultat = handle.join().unwrap();   // attend la fin, récupère 42
```

La closure doit souvent être `move` : le thread peut vivre plus longtemps que la fonction qui l'a lancé, il doit donc **posséder** ce qu'il utilise.

```rust
let donnees = vec![1, 2, 3];
let h = thread::spawn(move || donnees.iter().sum::<i32>());
```

## Les canaux : communiquer par messages

```rust
use std::sync::mpsc;

let (tx, rx) = mpsc::channel();
for id in 0..3 {
    let tx = tx.clone();             // un émetteur par thread
    thread::spawn(move || tx.send(id).unwrap());
}
drop(tx);                            // ferme notre émetteur
for msg in rx {                      // s'arrête quand tous les émetteurs sont fermés
    println!("reçu {msg}");
}
```

> ⚠️ Oublier `drop(tx)` : la boucle `for msg in rx` attend un message qui n'arrivera jamais… le programme ne se termine pas.

## Partager un état : `Arc<Mutex<T>>`

```rust
use std::sync::{Arc, Mutex};

let compteur = Arc::new(Mutex::new(0));
let mut handles = vec![];
for _ in 0..10 {
    let c = Arc::clone(&compteur);
    handles.push(thread::spawn(move || {
        *c.lock().unwrap() += 1;     // le verrou est relâché à la fin de l'instruction
    }));
}
for h in handles { h.join().unwrap(); }
println!("{}", *compteur.lock().unwrap()); // 10
```

- `Arc` = `Rc` avec un compteur **atomique** (sûr entre threads).
- `Mutex` = un verrou : un seul thread à la fois accède à la donnée.

## `Send` et `Sync`

Deux traits « marqueurs » que le compilateur vérifie :

- `Send` : le type peut être **envoyé** dans un autre thread ;
- `Sync` : le type peut être **partagé** (`&T`) entre threads.

`Rc` et `RefCell` ne sont ni l'un ni l'autre : essayer de les utiliser dans un thread donne une erreur de compilation (E0277). C'est cette vérification qui rend la concurrence « sans peur ».

> 💡 Pour aller plus loin : `std::thread::scope` (threads qui empruntent des données locales), `RwLock`, les atomiques, et la crate `rayon` pour paralléliser un itérateur en changeant `iter()` en `par_iter()`.
