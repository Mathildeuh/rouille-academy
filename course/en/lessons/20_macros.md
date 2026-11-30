# ✨ Macros

You've been using them from the start: `println!`, `vec!`, `format!`, `assert_eq!`… A macro **generates code** before compilation. You spot it by its `!`.

## Why macros?

- a **variable** number of arguments (`println!("{} {}", a, b)`),
- compile-time checks (the `println!` format is checked!),
- avoiding repetitive code.

## `macro_rules!`: declarative macros

They work by **pattern matching**, like a `match` on code:

```rust
macro_rules! bonjour {
    () => {
        println!("Hello!")
    };
    ($nom:expr) => {
        println!("Hello {}!", $nom)
    };
}

bonjour!();           // Hello!
bonjour!("Ferris");   // Hello Ferris!
```

## Fragments

| Fragment | Matches |
|---|---|
| `expr` | an expression: `1 + 2`, `f(x)` |
| `ident` | an identifier: `x`, `my_function` |
| `ty` | a type: `i32`, `Vec<String>` |
| `tt` | any "token tree" |
| `literal` | a literal: `42`, `"text"` |
| `pat` | a pattern |
| `block` | a `{ ... }` block |

## Repetitions

`$( ... ),*` captures a comma-separated list (0 or more); `+` means "1 or more", `?` "0 or 1".

```rust
macro_rules! ma_liste {
    ( $( $x:expr ),* $(,)? ) => {{
        let mut v = Vec::new();
        $( v.push($x); )*
        v
    }};
}

let v = ma_liste![1, 2, 3,];   // the trailing comma is accepted thanks to $(,)?
```

The double braces `{{ }}`: the outer pair belongs to the macro syntax, the inner pair is the generated **block**.

## Hygiene

Variables created inside a macro don't "leak" into the calling code, and an `expr` fragment stays one indivisible block: `carre!(1 + 2)` really is 9.

## Procedural macros

More powerful (and more complex), they're written in Rust and handle code as data. You use them with `#[derive(Debug)]`! Famous crates like `serde` (`#[derive(Serialize)]`) are full of them.

> 💡 Golden rule: a function when possible, a macro when necessary.
