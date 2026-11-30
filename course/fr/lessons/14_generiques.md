# 🧪 Les génériques

Les génériques permettent d'écrire du code **une fois** pour **plusieurs types**, sans perte de performance (le compilateur génère une version par type utilisé).

## Fonctions génériques

```rust
fn premier<T>(liste: &[T]) -> Option<&T> {
    liste.first()
}

premier(&[1, 2, 3]);       // T = i32
premier(&["a", "b"]);      // T = &str
```

## Les contraintes de trait

Que peut-on faire avec un `T` quelconque ? Presque rien ! Il faut dire ce qu'on attend :

```rust
fn plus_grand<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }     // > nécessite PartialOrd
}

fn afficher_tout<T: std::fmt::Display + Clone>(x: T) { }   // plusieurs contraintes
```

Avec beaucoup de contraintes, la clause `where` est plus lisible :

```rust
fn rapport<T, U>(t: T, u: U) -> String
where
    T: std::fmt::Display,
    U: std::fmt::Debug + Clone,
{
    format!("{t} / {u:?}")
}
```

## Structs et enums génériques

```rust
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T { &self.x }
}

// méthodes seulement pour Point<f64>
impl Point<f64> {
    fn distance_origine(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}
```

Tu les utilises déjà : `Vec<T>`, `Option<T>`, `Result<T, E>`, `HashMap<K, V>` sont génériques !

## Le turbofish `::<>`

Quand Rust ne peut pas deviner le type :

```rust
let n = "42".parse::<i32>().unwrap();
let v = (1..4).collect::<Vec<_>>();     // _ : « devine le reste »
```

> 💡 La « monomorphisation » : `plus_grand::<i32>` et `plus_grand::<f64>` deviennent deux fonctions distinctes dans le binaire. Zéro coût à l'exécution !
