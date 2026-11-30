# 🧵 Fearless concurrency

Rust promises "fearless concurrency": **data races** (two threads modifying the same data at the same time) are **caught at compile time**.

## Spawning threads

```rust
use std::thread;

let handle = thread::spawn(|| {
    println!("from another thread!");
    42
});
let resultat = handle.join().unwrap();   // waits for the end, gets 42
```

The closure often has to be `move`: the thread can live longer than the function that spawned it, so it must **own** what it uses.

```rust
let donnees = vec![1, 2, 3];
let h = thread::spawn(move || donnees.iter().sum::<i32>());
```

## Channels: talking through messages

```rust
use std::sync::mpsc;

let (tx, rx) = mpsc::channel();
for id in 0..3 {
    let tx = tx.clone();             // one sender per thread
    thread::spawn(move || tx.send(id).unwrap());
}
drop(tx);                            // closes our own sender
for msg in rx {                      // stops when every sender is closed
    println!("got {msg}");
}
```

> ⚠️ Forget `drop(tx)` and the `for msg in rx` loop waits for a message that will never come… the program never ends.

## Sharing state: `Arc<Mutex<T>>`

```rust
use std::sync::{Arc, Mutex};

let compteur = Arc::new(Mutex::new(0));
let mut handles = vec![];
for _ in 0..10 {
    let c = Arc::clone(&compteur);
    handles.push(thread::spawn(move || {
        *c.lock().unwrap() += 1;     // the lock is released at the end of the statement
    }));
}
for h in handles { h.join().unwrap(); }
println!("{}", *compteur.lock().unwrap()); // 10
```

- `Arc` = `Rc` with an **atomic** counter (safe across threads).
- `Mutex` = a lock: only one thread at a time reaches the data.

## `Send` and `Sync`

Two "marker" traits the compiler checks:

- `Send`: the type can be **sent** to another thread;
- `Sync`: the type can be **shared** (`&T`) between threads.

`Rc` and `RefCell` are neither: trying to use them in a thread gives a compile error (E0277). That check is what makes concurrency "fearless".

> 💡 To go further: `std::thread::scope` (threads that borrow local data), `RwLock`, atomics, and the `rayon` crate to parallelise an iterator by changing `iter()` into `par_iter()`.
