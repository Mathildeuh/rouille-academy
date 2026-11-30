# 🗂️ Modules and organisation

When a program grows, you split it into **modules**.

## Declaring a module

```rust
mod cuisine {
    pub fn preparer() -> String {
        format!("dish with {}", ingredient_secret())
    }

    fn ingredient_secret() -> &'static str {   // private
        "love"
    }

    pub mod four {
        pub fn chauffer() {}
    }
}

fn main() {
    cuisine::preparer();
    cuisine::four::chauffer();
    // cuisine::ingredient_secret(); ❌ private
}
```

**Everything is private by default.** `pub` makes an item visible outside its module.

## Struct visibility

```rust
pub struct Compte {
    pub titulaire: String,  // public
    solde: i64,             // private: reached through methods
}
```

Making `solde` private stops anyone from changing it any old way: that's **encapsulation**.

## Paths and `use`

```rust
use std::collections::HashMap;           // imports one item
use std::io::{self, Read, Write};        // several at once
use crate::cuisine::four;                 // from the crate root
use super::Compte;                        // from the parent module
```

## Modules in files

In a real project, `mod reseau;` in `main.rs` loads the file `src/reseau.rs` (or `src/reseau/mod.rs`):

```
src/
├── main.rs        mod reseau; mod jeu;
├── reseau.rs
└── jeu/
    ├── mod.rs     pub mod carte;
    └── carte.rs
```

## Crates and Cargo

- A **crate** is a compilation unit: a binary (`main.rs`) or a library (`lib.rs`).
- A **package** (a `Cargo.toml`) contains one or more crates.
- External dependencies are added with `cargo add name` and live on [crates.io](https://crates.io).

> 💡 Rouille Academy's mini-projects are real library crates: look at their `Cargo.toml` and their `tests/` folder!
