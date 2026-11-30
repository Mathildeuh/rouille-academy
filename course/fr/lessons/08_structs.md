# 🏗️ Les structs

Une **struct** regroupe des données liées sous un même nom.

## Définir et créer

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

Raccourci quand une variable porte le même nom que le champ :

```rust
fn nouveau(pseudo: String) -> Joueur {
    Joueur { pseudo, score: 0, actif: true }
}
```

Mise à jour à partir d'une autre instance :

```rust
let j2 = Joueur { score: 100, ..j };
```

## Méthodes : `impl`

```rust
impl Joueur {
    // fonction associée (pas de self) : un « constructeur »
    fn nouveau(pseudo: &str) -> Self {
        Joueur { pseudo: pseudo.to_string(), score: 0, actif: true }
    }

    // lecture
    fn est_champion(&self) -> bool {
        self.score >= 1000
    }

    // modification
    fn marquer(&mut self, points: u32) {
        self.score += points;
    }
}

let mut j = Joueur::nouveau("ferris");
j.marquer(50);
```

| Paramètre | Signification |
|---|---|
| `&self` | la méthode lit l'objet |
| `&mut self` | la méthode modifie l'objet |
| `self` | la méthode consomme l'objet |
| rien | fonction associée, appelée avec `Type::f()` |

## Tuple structs et structs unitaires

```rust
struct Metres(f64);      // tuple struct : un type qui a du sens
struct Couleur(u8, u8, u8);
struct Marqueur;         // struct unitaire, sans données
```

`Metres(5.0)` et `Secondes(5.0)` ne peuvent pas être confondus : le compilateur protège tes unités !

## `#[derive(...)]`

On peut demander au compilateur d'écrire certains traits pour nous :

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point { x: i32, y: i32 }

println!("{:?}", Point { x: 1, y: 2 }); // Debug
```
