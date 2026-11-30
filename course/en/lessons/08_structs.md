# 🏗️ Structs

A **struct** groups related data under one name.

## Defining and creating

```rust
struct Player {
    username: String,
    score: u32,
    active: bool,
}

let j = Player {
    username: String::from("ferris"),
    score: 0,
    active: true,
};
println!("{}", j.username);
```

Shorthand when a variable has the same name as the field:

```rust
fn new(username: String) -> Player {
    Player { username, score: 0, active: true }
}
```

Update syntax, from another instance:

```rust
let j2 = Player { score: 100, ..j };
```

## Methods: `impl`

```rust
impl Player {
    // associated function (no self): a "constructor"
    fn new(username: &str) -> Self {
        Player { username: username.to_string(), score: 0, active: true }
    }

    // reading
    fn is_champion(&self) -> bool {
        self.score >= 1000
    }

    // modifying
    fn mark(&mut self, points: u32) {
        self.score += points;
    }
}

let mut j = Player::new("ferris");
j.mark(50);
```

| Parameter | Meaning |
|---|---|
| `&self` | the method reads the object |
| `&mut self` | the method modifies the object |
| `self` | the method consumes the object |
| nothing | associated function, called with `Type::f()` |

## Tuple structs and unit structs

```rust
struct Meters(f64);      // tuple struct: a type with meaning
struct Color(u8, u8, u8);
struct Marker;         // unit struct, no data
```

`Meters(5.0)` and `Seconds(5.0)` can't be mixed up: the compiler protects your units!

## `#[derive(...)]`

You can ask the compiler to write some traits for you:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point { x: i32, y: i32 }

println!("{:?}", Point { x: 1, y: 2 }); // Debug
```
