# 🧬 Les traits

Un **trait** définit un **comportement partagé** : une liste de méthodes qu'un type s'engage à fournir. C'est proche des « interfaces » d'autres langages.

## Définir et implémenter

```rust
trait Saluer {
    fn nom(&self) -> String;

    // méthode avec implémentation par défaut
    fn saluer(&self) -> String {
        format!("Bonjour, je suis {}", self.nom())
    }
}

struct Crabe;

impl Saluer for Crabe {
    fn nom(&self) -> String {
        "Ferris".into()
    }
    // saluer() est hérité de la version par défaut
}
```

## Les traits en paramètre

```rust
fn presenter(x: &impl Saluer) {        // « n'importe quel type qui implémente Saluer »
    println!("{}", x.saluer());
}

fn presenter2<T: Saluer>(x: &T) {      // même chose, syntaxe générique
    println!("{}", x.saluer());
}
```

## Les traits de la bibliothèque standard

| Trait | Permet | Souvent dérivable ? |
|---|---|---|
| `Debug` | `{:?}` | oui |
| `Display` | `{}` et `.to_string()` | non, à écrire |
| `Clone` / `Copy` | `.clone()` / copie implicite | oui |
| `PartialEq` / `Eq` | `==` | oui |
| `PartialOrd` / `Ord` | `<`, `>`, tri | oui |
| `Default` | `Type::default()` | oui |
| `Hash` | clé de HashMap | oui |
| `From` / `Into` | conversions | non |
| `Iterator` | boucle `for`, `map`… | non |

```rust
use std::fmt;

struct Euros(f64);

impl fmt::Display for Euros {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.2} €", self.0)
    }
}
```

## Objets trait : `dyn Trait`

Pour une collection de types **différents** partageant un trait :

```rust
let animaux: Vec<Box<dyn Saluer>> = vec![Box::new(Crabe), Box::new(Robot)];
for a in &animaux {
    println!("{}", a.saluer());   // la bonne méthode est choisie à l'exécution
}
```

- `impl Trait` / génériques : résolu à la **compilation** (plus rapide, un seul type à la fois),
- `dyn Trait` : résolu à l'**exécution** (plus souple, plusieurs types mélangés).
