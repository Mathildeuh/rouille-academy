# 🧪 Generics

Generics let you write code **once** for **several types**, with no performance loss (the compiler generates one version per type used).

## Generic functions

```rust
fn premier<T>(liste: &[T]) -> Option<&T> {
    liste.first()
}

premier(&[1, 2, 3]);       // T = i32
premier(&["a", "b"]);      // T = &str
```

## Trait bounds

What can you do with any old `T`? Almost nothing! You have to say what you expect:

```rust
fn plus_grand<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }     // > needs PartialOrd
}

fn afficher_tout<T: std::fmt::Display + Clone>(x: T) { }   // several bounds
```

With many bounds, a `where` clause is easier to read:

```rust
fn rapport<T, U>(t: T, u: U) -> String
where
    T: std::fmt::Display,
    U: std::fmt::Debug + Clone,
{
    format!("{t} / {u:?}")
}
```

## Generic structs and enums

```rust
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T { &self.x }
}

// methods only for Point<f64>
impl Point<f64> {
    fn distance_origine(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}
```

You already use them: `Vec<T>`, `Option<T>`, `Result<T, E>`, `HashMap<K, V>` are generic!

## The turbofish `::<>`

When Rust can't infer the type:

```rust
let n = "42".parse::<i32>().unwrap();
let v = (1..4).collect::<Vec<_>>();     // _: "infer the rest"
```

> 💡 "Monomorphisation": `plus_grand::<i32>` and `plus_grand::<f64>` become two separate functions in the binary. Zero cost at runtime!
