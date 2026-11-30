# 🎭 Enums, match and Option

## Enums

An **enum** lists every possible value of a type:

```rust
enum Feu {
    Rouge,
    Orange,
    Vert,
}
```

And each variant can **carry data**:

```rust
enum Message {
    Quitter,
    Deplacer { x: i32, y: i32 },
    Ecrire(String),
    Couleur(u8, u8, u8),
}
```

## `match`: exhaustive and powerful

```rust
fn duree(f: Feu) -> u32 {
    match f {
        Feu::Rouge => 30,
        Feu::Orange => 3,
        Feu::Vert => 25,
    }
}
```

The compiler checks that **every case** is handled (otherwise: error E0004). If you add a variant later, it shows you every `match` to complete. Magic for avoiding oversights.

You can destructure, combine and filter:

```rust
match msg {
    Message::Quitter => println!("bye"),
    Message::Deplacer { x, y } => println!("to {x},{y}"),
    Message::Ecrire(texte) => println!("{texte}"),
    Message::Couleur(r, _, _) if r > 200 => println!("very red"),
    _ => println!("other"),  // the catch-all grabs the rest
}

match n {
    0 => "zero",
    1 | 2 | 3 => "small",
    4..=9 => "medium",
    _ => "large",
}
```

## `Option<T>`: the end of `null`

Rust has no `null`. A value that may be missing is an `Option`:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

```rust
fn diviser(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 { None } else { Some(a / b) }
}

match diviser(10.0, 2.0) {
    Some(r) => println!("result: {r}"),
    None => println!("can't divide"),
}
```

You can't use the value without handling the `None` case: no more "null pointer exceptions"!

## Shortcuts

```rust
if let Some(r) = diviser(1.0, 3.0) {
    println!("{r}");
}
let r = diviser(1.0, 0.0).unwrap_or(0.0);    // default value
let double = diviser(1.0, 2.0).map(|x| x * 2.0); // transforms if Some
let r = diviser(1.0, 2.0).unwrap();          // ⚠️ panics if None
```

> 💡 `unwrap()` is handy for trying things out, but in real code prefer `match`, `if let`, `unwrap_or` or `?` (Errors chapter).
