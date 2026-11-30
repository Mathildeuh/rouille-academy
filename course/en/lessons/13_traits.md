# 🧬 Traits

A **trait** defines **shared behaviour**: a list of methods a type promises to provide. It's close to "interfaces" in other languages.

## Defining and implementing

```rust
trait Saluer {
    fn nom(&self) -> String;

    // method with a default implementation
    fn saluer(&self) -> String {
        format!("Hello, I'm {}", self.nom())
    }
}

struct Crabe;

impl Saluer for Crabe {
    fn nom(&self) -> String {
        "Ferris".into()
    }
    // saluer() comes from the default version
}
```

## Traits as parameters

```rust
fn presenter(x: &impl Saluer) {        // "any type that implements Saluer"
    println!("{}", x.saluer());
}

fn presenter2<T: Saluer>(x: &T) {      // same thing, generic syntax
    println!("{}", x.saluer());
}
```

## Standard library traits

| Trait | Gives you | Often derivable? |
|---|---|---|
| `Debug` | `{:?}` | yes |
| `Display` | `{}` and `.to_string()` | no, write it |
| `Clone` / `Copy` | `.clone()` / implicit copy | yes |
| `PartialEq` / `Eq` | `==` | yes |
| `PartialOrd` / `Ord` | `<`, `>`, sorting | yes |
| `Default` | `Type::default()` | yes |
| `Hash` | HashMap key | yes |
| `From` / `Into` | conversions | no |
| `Iterator` | `for` loop, `map`… | no |

```rust
use std::fmt;

struct Euros(f64);

impl fmt::Display for Euros {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "€{:.2}", self.0)
    }
}
```

## Trait objects: `dyn Trait`

For a collection of **different** types sharing a trait:

```rust
let animaux: Vec<Box<dyn Saluer>> = vec![Box::new(Crabe), Box::new(Robot)];
for a in &animaux {
    println!("{}", a.saluer());   // the right method is picked at runtime
}
```

- `impl Trait` / generics: resolved at **compile time** (faster, one type at a time),
- `dyn Trait`: resolved at **runtime** (more flexible, several types mixed).
