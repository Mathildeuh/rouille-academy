# 📚 Collections

## `Vec<T>`: the growable array

```rust
let mut v: Vec<i32> = Vec::new();
v.push(1);
v.push(2);
let w = vec![1, 2, 3];          // the vec! macro

println!("{}", w[0]);           // panics if the index doesn't exist
println!("{:?}", w.get(10));    // None: the safe version

for x in &w { }                 // reading
for x in &mut v { *x *= 2; }    // modifying (* to reach the value)
```

Methods worth knowing: `len`, `is_empty`, `push`, `pop`, `insert`, `remove`, `contains`, `sort`, `dedup`, `retain`, `iter`, `first`, `last`, `extend`.

## `HashMap<K, V>`: the dictionary

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert("Léa", 10);
scores.insert("Max", 7);

if let Some(s) = scores.get("Léa") {
    println!("Léa: {s}");
}

for (name, score) in &scores {
    println!("{name} → {score}");
}
```

### The `entry` API

To "insert if missing, then modify" with a single lookup:

```rust
let mut account = HashMap::new();
for word in "a b a".split_whitespace() {
    *account.entry(word).or_insert(0) += 1;
}
// {"a": 2, "b": 1}
```

> 💡 A HashMap's order is **not** guaranteed. Need order? `BTreeMap` sorts the keys.

## `HashSet<T>`: the set

```rust
use std::collections::HashSet;

let a: HashSet<i32> = [1, 2, 3].into_iter().collect();
let b: HashSet<i32> = [2, 3, 4].into_iter().collect();
let common: Vec<_> = a.intersection(&b).collect();   // [2, 3] (any order)
```

Ideal to remove duplicates or test membership very quickly.

## The others

| Collection | Use |
|---|---|
| `VecDeque` | double-ended queue (add at the front AND at the back) |
| `BTreeMap` / `BTreeSet` | sorted versions |
| `BinaryHeap` | priority queue |
