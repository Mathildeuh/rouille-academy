# 🔢 Basic types

Rust is **statically typed**: every value has a type known at compile time. Good news: it often infers it for you.

## Integers

| Signed | Unsigned | Size |
|---|---|---|
| `i8` | `u8` | 8 bits |
| `i32` | `u32` | 32 bits (default: `i32`) |
| `i64` | `u64` | 64 bits |
| `isize` | `usize` | size of a pointer (indices!) |

```rust
let population: u64 = 8_000_000_000; // the _ make big numbers readable
let temperature: i8 = -12;
```

> 💡 An overflow (adding 1 to a `u8` that holds 255) makes the program **panic** in debug mode. Rust doesn't let silent bugs through.

## Floats

`f64` (default) and `f32`: `let pi = 3.14159;`

## No automatic conversion!

```rust
let a: u32 = 7;
let b: f64 = 2.0;
let c = a / b;          // ❌ E0277: cannot divide `u32` by `f64`
let c = a as f64 / b;   // ✅ explicit conversion with `as`
```

## Booleans and characters

```rust
let actif: bool = true;
let lettre: char = 'é';   // single quotes
let crabe: char = '🦀';   // one char = one Unicode character
```

## Tuples

A fixed-size group of values of various types:

```rust
let point: (i32, i32) = (3, -4);
let (x, y) = point;        // destructuring
println!("{}", point.0);   // access by position
```

A function can return several values thanks to a tuple: `fn min_max(...) -> (i32, i32)`.

## Arrays

**Fixed** size, same type for every element:

```rust
let notes: [u32; 3] = [12, 15, 18];
let zeros = [0; 10];      // ten zeros
println!("{}", notes[0]); // indices start at 0
```

An out-of-bounds access (`notes[10]`) makes the program panic: never a random memory read.

> 💡 For a list that grows, we'll use `Vec<T>` (Collections chapter).
