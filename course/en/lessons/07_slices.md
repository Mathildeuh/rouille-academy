# ✂️ Strings and slices

## `String` and `&str`

Rust has two main string types:

| | `String` | `&str` |
|---|---|---|
| Owns the text? | yes (on the heap) | no, it's a view |
| Can change? | yes (if `mut`) | no |
| Example | `String::from("abc")` | `"abc"` (literal) |

```rust
let mut s = String::from("Hello");
s.push_str(", Ferris");
let view: &str = &s;          // a String lends itself as a &str
let word: &str = &s[0..5];    // a slice: "Hello"
```

> 💡 For parameters, prefer `&str`: it accepts both `&String` and literals. The extension's coach will remind you!

## Building strings

```rust
let first_name = "Ferris";
let s1 = format!("Hi {first_name}!");      // the handiest
let s2 = String::from("a") + "b";      // String + &str
let s3 = "text".to_string();
```

## Slices

A slice is a view on **part** of a collection, without copying:

```rust
let numbers = [10, 20, 30, 40, 50];
let mid: &[i32] = &numbers[1..4];  // [20, 30, 40]
let begin = &numbers[..2];            // [10, 20]
let end = &numbers[3..];              // [40, 50]
```

`&[T]` accepts an array, a `Vec<T>`, or a piece of them: it's the ideal type for parameters.

## Unicode: careful with indices!

A `String` is encoded in **UTF-8**: "é" takes 2 bytes, "🦀" takes 4. So:

```rust
let s = "été";
// s[0]      ❌ forbidden: a byte index doesn't always land on a character
s.len();           // 5 (bytes!)
s.chars().count(); // 3 (characters)
for c in s.chars() { /* é, t, é */ }
```

Useful methods: `split_whitespace()`, `trim()`, `to_uppercase()`, `contains()`, `find()`, `replace()`, `starts_with()`, `split(',')`, `lines()`.
