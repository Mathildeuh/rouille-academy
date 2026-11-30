# ⏳ Lifetimes

Lifetimes are the most feared part of Rust… for no good reason. They **change nothing** at runtime: they're just **labels** that help the compiler check that no reference outlives its data.

## The problem

```rust
fn le_plus_long(x: &str, y: &str) -> &str {   // ❌ E0106
    if x.len() > y.len() { x } else { y }
}
```

Is the result tied to `x` or to `y`? Rust can't guess, so it can't check that the caller uses it correctly.

## The solution: an annotation

```rust
fn le_plus_long<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

Read it as: "for some duration `'a`, if x and y live at least `'a`, the result also lives `'a`". In practice: the result is valid as long as **both** arguments are.

```rust
let a = String::from("long text");
let resultat;
{
    let b = String::from("short");
    resultat = le_plus_long(&a, &b);
} // b is destroyed here…
println!("{resultat}"); // ❌ …so resultat could point to nothing
```

## The elision rules

Most of the time you write **nothing**, because Rust applies three rules:

1. each reference parameter gets its own lifetime;
2. if there's **only one** input reference, the output takes its lifetime;
3. if one of the parameters is `&self`, the output takes the lifetime of `self`.

```rust
fn premier_mot(s: &str) -> &str { ... }   // OK thanks to rule 2
```

## Structs holding references

```rust
struct Extrait<'a> {
    texte: &'a str,
}

impl<'a> Extrait<'a> {
    fn texte(&self) -> &'a str { self.texte }
}
```

"An `Extrait` can't live longer than the text it quotes."

## `'static`

`'static` means "valid for the whole program". String literals are: `let s: &'static str = "hello";`

> 💡 If you're fighting lifetimes, first ask yourself: "do I really need to return a reference?" Returning an owned value (`String`) is often the simplest solution.
