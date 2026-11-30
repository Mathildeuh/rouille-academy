# 🔑 Ownership

This is **THE** concept that makes Rust unique. It manages memory **without a garbage collector** and **without freeing anything by hand**, and it's all checked at compile time.

## The three rules

1. Every value has **an owner** (a variable).
2. There is **only one owner** at a time.
3. When the owner goes out of scope (`}`), the value is **freed**.

```rust
{
    let s = String::from("hello"); // s owns the string
    // ...
} // s goes out of scope: the memory is freed automatically
```

## Moves

```rust
let a = String::from("Ferris");
let b = a;              // ownership goes from a to b
println!("{a}");        // ❌ E0382: borrow of moved value: `a`
```

Why? If `a` and `b` both owned the string, it would be freed **twice**. Rust prevents that by invalidating `a`.

Passing a value to a function moves it too:

```rust
fn afficher(s: String) { println!("{s}"); }

let nom = String::from("Ferris");
afficher(nom);
afficher(nom); // ❌ nom was already given away
```

## The solutions

1. **Clone** (deep copy, costs memory): `afficher(nom.clone());`
2. **Give the value back**: the function returns it at the end.
3. **Borrow** with `&` (next chapter): the best solution most of the time.

## `Copy`: simple types

Integers, floats, `bool`, `char` and tuples of these types are **copied** instead of moved:

```rust
let x = 5;
let y = x;
println!("{x} {y}"); // ✅ x is still valid
```

A struct can become `Copy` with `#[derive(Clone, Copy)]`, if all its fields are `Copy` (no `String` or `Vec` inside!).

> 💡 Don't lose heart: everyone "fights" the borrow checker at first. Read its messages: they explain the problem precisely, and often suggest the fix.
