# 🔁 Closures and iterators

## Closures

A **closure** is an anonymous function that can **capture** its environment:

```rust
let bonus = 10;
let ajouter_bonus = |x| x + bonus;   // captures bonus
println!("{}", ajouter_bonus(5));    // 15

let carre = |x: i32| -> i32 { x * x };
```

Depending on what it does with its captures, a closure implements:

| Trait | What it does with its captures | Calls |
|---|---|---|
| `Fn` | reads them | as many as you like |
| `FnMut` | modifies them | as many as you like |
| `FnOnce` | consumes them (moves them out) | only once |

The `move` keyword forces capture **by value**, essential when the closure must outlive the function (returned, or sent to a thread):

```rust
fn multiplicateur(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x * n
}
```

## Iterators

An iterator produces a sequence of values. Three ways to go through a collection:

```rust
v.iter()        // &T      (borrow)
v.iter_mut()    // &mut T  (modify)
v.into_iter()   // T       (consumes the collection)
```

### Adapters (lazy)

```rust
let resultat: Vec<i32> = (1..=10)
    .filter(|x| x % 2 == 0)   // keeps the even ones
    .map(|x| x * x)           // squares them
    .take(3)                  // the first 3
    .collect();               // [4, 16, 36]
```

Nothing is computed before the final `collect()`: iterators are **lazy** and as fast as a hand-written loop.

The most useful: `map`, `filter`, `enumerate`, `zip`, `rev`, `skip`, `take`, `chain`, `flat_map`, `take_while`, `peekable`.

### Consumers

```rust
let v = vec![3, 1, 4, 1, 5];
v.iter().sum::<i32>();          // 14
v.iter().count();               // 5
v.iter().max();                 // Some(&5)
v.iter().any(|&x| x > 4);       // true
v.iter().all(|&x| x > 0);       // true
v.iter().position(|&x| x == 4); // Some(2)
v.iter().fold(0, |acc, x| acc + x);
```

## Writing your own iterator

```rust
struct Compteur { n: u32 }

impl Iterator for Compteur {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.n < 5 { self.n += 1; Some(self.n) } else { None }
    }
}
```

In exchange for `next()`, you get every other method **for free**!
