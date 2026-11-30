# 🧩 Functions and expressions

## Declaring a function

```rust
fn ajouter(a: i32, b: i32) -> i32 {
    a + b
}
```

- **parameter types are required**: the signature is a contract;
- `-> i32` gives the returned type;
- names are written in `snake_case`.

## The last expression is returned

Notice there's no `;` after `a + b`: it's an **expression**, and the last expression of a block is its value.

```rust
fn double(x: i32) -> i32 {
    x * 2      // ✅ returned
}

fn double_casse(x: i32) -> i32 {
    x * 2;     // ❌ E0308: the ; turns the expression into a statement, which is ()
}
```

You can also use `return x;` to leave early, but at the end of a function you simply write the value.

## (Almost) everything is an expression

A `{ }` block is worth its last line:

```rust
let y = {
    let x = 3;
    x * x + 1
}; // y is 10
```

It also works with `if` and `match` (next chapters): it's one of Rust's key ideas.

## Printing: `println!`

```rust
let nom = "Ferris";
println!("Hello {nom}!");              // a variable right inside the {}
println!("{} + {} = {}", 2, 3, 2 + 3);
println!("{:.2}", 3.14159);            // 2 decimals: 3.14
println!("{:?}", (1, "two"));          // debug output
```

> 💡 `println!` ends with `!`: it's a **macro**, not a function. You'll write your own in chapter 20!
