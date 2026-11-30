# 🏗️ Structs

A **struct** groups related data under one name.

## Defining and creating

```rust
struct Joueur {
    pseudo: String,
    score: u32,
    actif: bool,
}

let j = Joueur {
    pseudo: String::from("ferris"),
    score: 0,
    actif: true,
};
println!("{}", j.pseudo);
```

Shorthand when a variable has the same name as the field:

```rust
fn nouveau(pseudo: String) -> Joueur {
    Joueur { pseudo, score: 0, actif: true }
}
```

Update syntax, from another instance:

```rust
let j2 = Joueur { score: 100, ..j };
```

## Methods: `impl`

```rust
impl Joueur {
    // associated function (no self): a "constructor"
    fn nouveau(pseudo: &str) -> Self {
        Joueur { pseudo: pseudo.to_string(), score: 0, actif: true }
    }

    // reading
    fn est_champion(&self) -> bool {
        self.score >= 1000
    }

    // modifying
    fn marquer(&mut self, points: u32) {
        self.score += points;
    }
}

let mut j = Joueur::nouveau("ferris");
j.marquer(50);
```

| Parameter | Meaning |
|---|---|
| `&self` | the method reads the object |
| `&mut self` | the method modifies the object |
| `self` | the method consumes the object |
| nothing | associated function, called with `Type::f()` |

## Tuple structs and unit structs

```rust
struct Metres(f64);      // tuple struct: a type with meaning
struct Couleur(u8, u8, u8);
struct Marqueur;         // unit struct, no data
```

`Metres(5.0)` and `Secondes(5.0)` can't be mixed up: the compiler protects your units!

## `#[derive(...)]`

You can ask the compiler to write some traits for you:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point { x: i32, y: i32 }

println!("{:?}", Point { x: 1, y: 2 }); // Debug
```
