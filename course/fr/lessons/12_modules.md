# 🗂️ Modules et organisation

Quand un programme grandit, on le découpe en **modules**.

## Déclarer un module

```rust
mod cuisine {
    pub fn preparer() -> String {
        format!("plat avec {}", ingredient_secret())
    }

    fn ingredient_secret() -> &'static str {   // privé
        "amour"
    }

    pub mod four {
        pub fn chauffer() {}
    }
}

fn main() {
    cuisine::preparer();
    cuisine::four::chauffer();
    // cuisine::ingredient_secret(); ❌ privé
}
```

**Tout est privé par défaut.** `pub` rend un élément visible à l'extérieur de son module.

## Visibilité des structs

```rust
pub struct Compte {
    pub titulaire: String,  // public
    solde: i64,             // privé : on y accède via des méthodes
}
```

Rendre `solde` privé empêche n'importe qui de le modifier n'importe comment : c'est l'**encapsulation**.

## Les chemins et `use`

```rust
use std::collections::HashMap;           // importe un élément
use std::io::{self, Read, Write};        // plusieurs d'un coup
use crate::cuisine::four;                 // depuis la racine de la crate
use super::Compte;                        // depuis le module parent
```

## Modules dans des fichiers

Dans un vrai projet, `mod reseau;` dans `main.rs` charge le fichier `src/reseau.rs` (ou `src/reseau/mod.rs`) :

```
src/
├── main.rs        mod reseau; mod jeu;
├── reseau.rs
└── jeu/
    ├── mod.rs     pub mod carte;
    └── carte.rs
```

## Crates et Cargo

- Une **crate** est une unité de compilation : un binaire (`main.rs`) ou une bibliothèque (`lib.rs`).
- Un **package** (un `Cargo.toml`) contient une ou plusieurs crates.
- Les dépendances externes s'ajoutent avec `cargo add nom` et se trouvent sur [crates.io](https://crates.io).

> 💡 Les mini-projets de Rouille Academy sont de vraies crates bibliothèques : regarde leur `Cargo.toml` et leur dossier `tests/` !
