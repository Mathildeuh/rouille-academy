# 🎭 Enums, match et Option

## Les enums

Un **enum** liste toutes les valeurs possibles d'un type :

```rust
enum Feu {
    Rouge,
    Orange,
    Vert,
}
```

Et chaque variante peut **porter des données** :

```rust
enum Message {
    Quitter,
    Deplacer { x: i32, y: i32 },
    Ecrire(String),
    Couleur(u8, u8, u8),
}
```

## `match` : exhaustif et puissant

```rust
fn duree(f: Feu) -> u32 {
    match f {
        Feu::Rouge => 30,
        Feu::Orange => 3,
        Feu::Vert => 25,
    }
}
```

Le compilateur vérifie que **tous les cas** sont traités (sinon : erreur E0004). Si tu ajoutes une variante plus tard, il te montrera tous les `match` à compléter. Magique pour éviter les oublis.

On peut déstructurer, combiner et filtrer :

```rust
match msg {
    Message::Quitter => println!("bye"),
    Message::Deplacer { x, y } => println!("vers {x},{y}"),
    Message::Ecrire(texte) => println!("{texte}"),
    Message::Couleur(r, _, _) if r > 200 => println!("très rouge"),
    _ => println!("autre"),  // le joker attrape le reste
}

match n {
    0 => "zéro",
    1 | 2 | 3 => "petit",
    4..=9 => "moyen",
    _ => "grand",
}
```

## `Option<T>` : la fin de `null`

Rust n'a pas de `null`. Une valeur qui peut manquer est une `Option` :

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
    Some(r) => println!("résultat : {r}"),
    None => println!("division impossible"),
}
```

Impossible d'utiliser la valeur sans gérer le cas `None` : fini les « null pointer exception » !

## Les raccourcis

```rust
if let Some(r) = diviser(1.0, 3.0) {
    println!("{r}");
}
let r = diviser(1.0, 0.0).unwrap_or(0.0);    // valeur par défaut
let double = diviser(1.0, 2.0).map(|x| x * 2.0); // transforme si Some
let r = diviser(1.0, 2.0).unwrap();          // ⚠️ panique si None
```

> 💡 `unwrap()` est pratique pour essayer, mais dans du vrai code préfère `match`, `if let`, `unwrap_or` ou `?` (chapitre Erreurs).
