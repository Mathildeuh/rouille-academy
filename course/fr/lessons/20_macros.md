# ✨ Les macros

Tu en utilises depuis le début : `println!`, `vec!`, `format!`, `assert_eq!`… Une macro **génère du code** avant la compilation. On la reconnaît au `!`.

## Pourquoi des macros ?

- nombre d'arguments **variable** (`println!("{} {}", a, b)`),
- vérifications à la compilation (le format de `println!` est vérifié !),
- éviter du code répétitif.

## `macro_rules!` : les macros déclaratives

Elles fonctionnent par **correspondance de motifs**, comme un `match` sur du code :

```rust
macro_rules! bonjour {
    () => {
        println!("Bonjour !")
    };
    ($nom:expr) => {
        println!("Bonjour {} !", $nom)
    };
}

bonjour!();           // Bonjour !
bonjour!("Ferris");   // Bonjour Ferris !
```

## Les fragments

| Fragment | Correspond à |
|---|---|
| `expr` | une expression : `1 + 2`, `f(x)` |
| `ident` | un identifiant : `x`, `ma_fonction` |
| `ty` | un type : `i32`, `Vec<String>` |
| `tt` | un « token tree » quelconque |
| `literal` | un littéral : `42`, `"texte"` |
| `pat` | un motif |
| `block` | un bloc `{ ... }` |

## Les répétitions

`$( ... ),*` capture une liste séparée par des virgules (0 ou plus) ; `+` signifie « 1 ou plus », `?` « 0 ou 1 ».

```rust
macro_rules! ma_liste {
    ( $( $x:expr ),* $(,)? ) => {{
        let mut v = Vec::new();
        $( v.push($x); )*
        v
    }};
}

let v = ma_liste![1, 2, 3,];   // la virgule finale est acceptée grâce à $(,)?
```

Les doubles accolades `{{ }}` : l'extérieur appartient à la syntaxe de la macro, l'intérieur est le **bloc** généré.

## L'hygiène

Les variables créées dans une macro ne « fuient » pas dans le code appelant, et un fragment `expr` reste un bloc indivisible : `carre!(1 + 2)` vaut bien 9.

## Les macros procédurales

Plus puissantes (et plus complexes), elles sont écrites en Rust et manipulent le code comme des données. Tu en utilises avec `#[derive(Debug)]` ! Des crates célèbres comme `serde` (`#[derive(Serialize)]`) en sont pleines.

> 💡 Règle d'or : une fonction si possible, une macro si nécessaire.
