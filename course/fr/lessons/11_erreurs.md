# 🚨 La gestion des erreurs

Rust distingue deux sortes d'erreurs.

## 1. Les erreurs irrécupérables : `panic!`

Un bug, une situation impossible : le programme s'arrête.

```rust
panic!("ça ne devrait jamais arriver");
let v = vec![1];
v[99]; // panique : index hors limites
```

## 2. Les erreurs attendues : `Result<T, E>`

Un fichier absent, une saisie invalide… Ce sont des cas normaux qu'on doit gérer.

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

```rust
fn diviser(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("division par zéro".to_string())
    } else {
        Ok(a / b)
    }
}

match diviser(10, 0) {
    Ok(r) => println!("{r}"),
    Err(e) => println!("Erreur : {e}"),
}
```

## L'opérateur `?`

Écrire des `match` partout serait pénible. `?` propage l'erreur automatiquement :

```rust
use std::num::ParseIntError;

fn somme(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;   // si erreur → return Err(...)
    let y: i32 = b.parse()?;
    Ok(x + y)
}
```

`?` marche aussi avec `Option` (dans une fonction qui renvoie `Option`).

## Créer ses propres erreurs

```rust
use std::fmt;

#[derive(Debug)]
enum ConfigErreur {
    Manquante(String),
    Invalide { cle: String, valeur: String },
}

impl fmt::Display for ConfigErreur {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigErreur::Manquante(c) => write!(f, "clé manquante : {c}"),
            ConfigErreur::Invalide { cle, valeur } => write!(f, "{cle} = {valeur} est invalide"),
        }
    }
}
```

Avec `impl From<AutreErreur> for MonErreur`, l'opérateur `?` convertit automatiquement les erreurs.

## Les méthodes utiles

| Méthode | Effet |
|---|---|
| `unwrap()` | valeur ou panique |
| `expect("msg")` | valeur ou panique avec message |
| `unwrap_or(v)` | valeur ou valeur par défaut |
| `map_err(f)` | transforme l'erreur |
| `ok_or(e)` | `Option` → `Result` |
| `is_ok()` / `is_err()` | tests |

> 💡 Dans une application, les crates `anyhow` et `thiserror` simplifient encore tout ça. Mais il faut d'abord comprendre ce qu'elles font : c'est l'objet de ce chapitre.
