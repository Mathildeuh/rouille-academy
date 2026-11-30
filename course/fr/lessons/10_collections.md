# 📚 Les collections

## `Vec<T>` : le tableau dynamique

```rust
let mut v: Vec<i32> = Vec::new();
v.push(1);
v.push(2);
let w = vec![1, 2, 3];          // la macro vec!

println!("{}", w[0]);           // panique si l'indice n'existe pas
println!("{:?}", w.get(10));    // None : version sûre

for x in &w { }                 // lecture
for x in &mut v { *x *= 2; }    // modification (* pour accéder à la valeur)
```

Méthodes à connaître : `len`, `is_empty`, `push`, `pop`, `insert`, `remove`, `contains`, `sort`, `dedup`, `retain`, `iter`, `first`, `last`, `extend`.

## `HashMap<K, V>` : le dictionnaire

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert("Léa", 10);
scores.insert("Max", 7);

if let Some(s) = scores.get("Léa") {
    println!("Léa : {s}");
}

for (nom, score) in &scores {
    println!("{nom} → {score}");
}
```

### L'API `entry`

Pour « insérer si absent, puis modifier » en une seule recherche :

```rust
let mut compte = HashMap::new();
for mot in "a b a".split_whitespace() {
    *compte.entry(mot).or_insert(0) += 1;
}
// {"a": 2, "b": 1}
```

> 💡 L'ordre d'une HashMap n'est **pas** garanti. Besoin d'ordre ? `BTreeMap` trie les clés.

## `HashSet<T>` : l'ensemble

```rust
use std::collections::HashSet;

let a: HashSet<i32> = [1, 2, 3].into_iter().collect();
let b: HashSet<i32> = [2, 3, 4].into_iter().collect();
let communs: Vec<_> = a.intersection(&b).collect();   // [2, 3] (ordre quelconque)
```

Idéal pour retirer des doublons ou tester l'appartenance très rapidement.

## Les autres

| Collection | Usage |
|---|---|
| `VecDeque` | file à double extrémité (ajouts devant ET derrière) |
| `BTreeMap` / `BTreeSet` | versions triées |
| `BinaryHeap` | file de priorité |
