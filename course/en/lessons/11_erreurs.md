# 🚨 Error handling

Rust tells two kinds of errors apart.

## 1. Unrecoverable errors: `panic!`

A bug, an impossible situation: the program stops.

```rust
panic!("this should never happen");
let v = vec![1];
v[99]; // panics: index out of bounds
```

## 2. Expected errors: `Result<T, E>`

A missing file, invalid input… These are normal cases you must handle.

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

```rust
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

match divide(10, 0) {
    Ok(r) => println!("{r}"),
    Err(e) => println!("Error: {e}"),
}
```

## The `?` operator

Writing `match` everywhere would be tedious. `?` passes the error up automatically:

```rust
use std::num::ParseIntError;

fn sum(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;   // on error → return Err(...)
    let y: i32 = b.parse()?;
    Ok(x + y)
}
```

`?` also works with `Option` (in a function that returns `Option`).

## Creating your own errors

```rust
use std::fmt;

#[derive(Debug)]
enum ConfigError {
    Missing(String),
    Invalid { key: String, value: String },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::Missing(c) => write!(f, "missing key: {c}"),
            ConfigError::Invalid { key, value } => write!(f, "{key} = {value} is invalid"),
        }
    }
}
```

With `impl From<OtherError> for MyError`, the `?` operator converts errors automatically.

## Useful methods

| Method | Effect |
|---|---|
| `unwrap()` | value or panic |
| `expect("msg")` | value or panic with a message |
| `unwrap_or(v)` | value or default value |
| `map_err(f)` | transforms the error |
| `ok_or(e)` | `Option` → `Result` |
| `is_ok()` / `is_err()` | tests |

> 💡 In an application, the `anyhow` and `thiserror` crates make all this even simpler. But you have to understand what they do first: that's what this chapter is about.
