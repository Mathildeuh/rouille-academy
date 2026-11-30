# 🤝 References and borrowing

Giving your value away at every function call is tiring. You can **lend** it instead: that's a **borrow**, written `&`.

## Immutable reference: `&T`

```rust
fn longueur(s: &String) -> usize {
    s.len()
}

let nom = String::from("Ferris");
let n = longueur(&nom);   // we lend nom
println!("{nom}: {n}");   // ✅ nom still belongs to us
```

The function can **read**, not modify.

## Mutable reference: `&mut T`

```rust
fn ajouter_point(s: &mut String) {
    s.push('.');
}

let mut phrase = String::from("Hello");
ajouter_point(&mut phrase);
```

Three `mut`s are needed: the variable, the parameter type and the call. It's explicit: you see right away who can modify what.

## The golden rule

At any given moment, you can have **either**:

- as many `&` references as you like,
- **or** a single `&mut` reference.

```rust
let mut v = vec![1, 2, 3];
let premier = &v[0];     // borrowed for reading…
v.push(4);               // ❌ E0502: …during a modification!
println!("{premier}");
```

Why is it dangerous? `push` may **move** the vector in memory to grow it: `premier` would then point to freed memory. In C, that's a classic bug; in Rust, it doesn't compile.

Solution: finish using `premier` before the `push`, or copy the value (`let premier = v[0];`).

## No dangling references

A reference can never live longer than the data it points to. The compiler checks it (we'll dig deeper with **lifetimes**).

> 💡 Rust reflex: when a function only needs to read, take a `&`. When it must modify, take a `&mut`. Take the value only if the function really has to keep it.
