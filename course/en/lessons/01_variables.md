# 📦 Variables and mutability

Welcome! In this first chapter, you'll learn to **store values** in variables… and discover Rust's first quirk: by default, **nothing changes**.

## Declaring a variable: `let`

```rust
let age = 8;
let nom = "Ferris";
println!("{nom} is {age} years old");
```

Rust **infers the type** on its own (here `i32` and `&str`). You can also write it explicitly:

```rust
let age: u32 = 8;
```

## Immutable by default

```rust
let score = 10;
score = 20; // ❌ error E0384: cannot assign twice to immutable variable
```

That's on purpose: a value that doesn't change is easier to understand and to share. When a variable **must** change, you say so with `mut`:

```rust
let mut score = 10;
score += 5; // ✅
```

> 💡 The compiler also warns you when you add a needless `mut`. Listen to it: it's your best teacher.

## Shadowing

You can declare a variable with the same name again. The new one **shadows** the old one, and can even change type:

```rust
let saisie = "42";          // &str
let saisie: i32 = saisie.parse().unwrap(); // i32
```

That's different from `mut`: you create a **new** variable.

## Constants: `const`

```rust
const VITESSE_MAX: u32 = 130;
```

- in CAPITALS by convention,
- the type is **required**,
- the value must be known at compile time.

## Key points

| Keyword | Can change? | Type required? |
|---|---|---|
| `let` | no | no (inferred) |
| `let mut` | yes | no |
| `const` | never | yes |

> 🗒️ The code of the exercises uses French names (`nom` = name, `saisie` = input…): it's shared with the French version of the course. The comments explain everything.

👉 On to the exercises! In VS Code, save the file to have it checked, or run `cargo rouille watch` in a terminal.
