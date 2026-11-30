# ✅ Writing tests

Tests are built into Rust and Cargo: nothing to install.

## Unit tests

They go in the same file, in a `tests` module compiled only for tests:

```rust
fn ajouter(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]
mod tests {
    use super::*;   // access to the parent module's code

    #[test]
    fn additionne() {
        assert_eq!(ajouter(2, 2), 4);
    }
}
```

Run them with `cargo test`. (That's what `cargo rouille` does to check your exercises!)

## Assertions

```rust
assert!(condition);
assert!(x > 0, "x should be positive, it's {x}");  // custom message
assert_eq!(left, right);
assert_ne!(left, right);
```

When it fails, `assert_eq!` prints both values (`left` and `right`): read them carefully, they tell you everything.

## Testing a panic

```rust
#[test]
#[should_panic(expected = "zéro")]
fn division_par_zero() {
    diviser(1, 0);
}
```

## Tests that return `Result`

```rust
#[test]
fn parse() -> Result<(), String> {
    let n: i32 = "42".parse().map_err(|e| format!("{e}"))?;
    assert_eq!(n, 42);
    Ok(())
}
```

## Integration tests

In the `tests/` folder at the root of a library crate: each file is a separate crate that uses your library **like an outside user**, through its public API.

```
projets/calculatrice/
├── src/lib.rs
└── tests/
    ├── etape1.rs    use calculatrice::tokeniser;
    └── etape2.rs
```

## Handy commands

```
cargo test                    all the tests
cargo test name               only those whose name contains "name"
cargo test -- --nocapture     shows the tests' println! output
cargo test -- --ignored       runs the tests marked #[ignore]
```

> 💡 TDD (Test Driven Development): write the test first, watch it fail, then write the code. That's exactly how Rouille Academy works!
