# 🧬 Traits

A **trait** defines **shared behaviour**: a list of methods a type promises to provide. It's close to "interfaces" in other languages.

## Defining and implementing

```rust
trait Greet {
    fn name(&self) -> String;

    // method with a default implementation
    fn greet(&self) -> String {
        format!("Hello, I'm {}", self.name())
    }
}

struct Crab;

impl Greet for Crab {
    fn name(&self) -> String {
        "Ferris".into()
    }
    // greet() comes from the default version
}
```

## Traits as parameters

```rust
fn introduce(x: &impl Greet) {        // "any type that implements Saluer"
    println!("{}", x.greet());
}

fn introduce2<T: Greet>(x: &T) {      // same thing, generic syntax
    println!("{}", x.greet());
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
let animals: Vec<Box<dyn Greet>> = vec![Box::new(Crab), Box::new(Robot)];
for a in &animals {
    println!("{}", a.greet());   // the right method is picked at runtime
}
```

- `impl Trait` / generics: resolved at **compile time** (faster, one type at a time),
- `dyn Trait`: resolved at **runtime** (more flexible, several types mixed).
