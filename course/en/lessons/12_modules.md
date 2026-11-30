# 🗂️ Modules and organisation

When a program grows, you split it into **modules**.

## Declaring a module

```rust
mod kitchen {
    pub fn prepare() -> String {
        format!("dish with {}", secret_ingredient())
    }

    fn secret_ingredient() -> &'static str {   // private
        "love"
    }

    pub mod four {
        pub fn heat() {}
    }
}

fn main() {
    kitchen::prepare();
    kitchen::four::heat();
    // kitchen::secret_ingredient(); ❌ private
}
```

**Everything is private by default.** `pub` makes an item visible outside its module.

## Struct visibility

```rust
pub struct Account {
    pub owner: String,  // public
    balance: i64,             // private: reached through methods
}
```

Making `balance` private stops anyone from changing it any old way: that's **encapsulation**.

## Paths and `use`

```rust
use std::collections::HashMap;           // imports one item
use std::io::{self, Read, Write};        // several at once
use crate::kitchen::four;                 // from the crate root
use super::Account;                        // from the parent module
```

## Modules in files

In a real project, `mod network;` in `main.rs` loads the file `src/network.rs` (or `src/network/mod.rs`):

```
src/
├── main.rs        mod network; mod game;
├── network.rs
└── game/
    ├── mod.rs     pub mod map;
    └── map.rs
```

## Crates and Cargo

- A **crate** is a compilation unit: a binary (`main.rs`) or a library (`lib.rs`).
- A **package** (a `Cargo.toml`) contains one or more crates.
- External dependencies are added with `cargo add name` and live on [crates.io](https://crates.io).

> 💡 Rouille Academy's mini-projects are real library crates: look at their `Cargo.toml` and their `tests/` folder!
