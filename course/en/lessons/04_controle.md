# 🔀 Control flow

## `if` / `else`

```rust
if temperature > 30 {
    println!("It's hot");
} else if temperature < 5 {
    println!("It's cold");
} else {
    println!("It's nice");
}
```

The condition must be a **`bool`**: `if 1 { }` doesn't compile (no magic conversion).

### `if` is an expression

```rust
let parity = if n % 2 == 0 { "even" } else { "odd" };
```

Every branch must then return the **same type**, and the `else` becomes required (otherwise what would the expression be worth?).

## Loops

### `for`: the most used

```rust
for i in 1..=5 {      // 1, 2, 3, 4, 5  (..= includes the end)
    println!("{i}");
}
for i in 0..3 { }     // 0, 1, 2        (.. excludes the end)
for fruit in ["apple", "kiwi"] { }
```

### `while`: as long as…

```rust
let mut n = 10;
while n > 0 {
    n -= 3;
}
```

### `loop`: forever (until `break`)

```rust
let mut attempts = 0;
let result = loop {
    attempts += 1;
    if attempts == 3 {
        break attempts * 10;   // the loop is worth 30
    }
};
```

`break value` turns `loop` into an expression: handy to "try again until it works".

`continue` jumps straight to the next iteration.

## Loop labels

To leave an outer loop from an inner loop:

```rust
'outer: for x in 0..10 {
    for y in 0..10 {
        if x * y == 42 {
            break 'outer;
        }
    }
}
```

> 💡 `match`, Rust's super-`if`, arrives in chapter 9.
