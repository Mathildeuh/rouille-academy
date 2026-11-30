# 🔁 Closures et itérateurs

## Les closures

Une **closure** est une fonction anonyme qui peut **capturer** son environnement :

```rust
let bonus = 10;
let ajouter_bonus = |x| x + bonus;   // capture bonus
println!("{}", ajouter_bonus(5));    // 15

let carre = |x: i32| -> i32 { x * x };
```

Selon ce qu'elle fait de ses captures, une closure implémente :

| Trait | Ce qu'elle fait de ses captures | Appels |
|---|---|---|
| `Fn` | les lit | autant qu'on veut |
| `FnMut` | les modifie | autant qu'on veut |
| `FnOnce` | les consomme (les déplace) | une seule fois |

Le mot-clé `move` force la capture **par valeur**, indispensable quand la closure doit survivre à la fonction (renvoyée, ou envoyée dans un thread) :

```rust
fn multiplicateur(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x * n
}
```

## Les itérateurs

Un itérateur produit une suite de valeurs. Trois façons de parcourir une collection :

```rust
v.iter()        // &T      (emprunt)
v.iter_mut()    // &mut T  (modification)
v.into_iter()   // T       (consomme la collection)
```

### Adaptateurs (paresseux)

```rust
let resultat: Vec<i32> = (1..=10)
    .filter(|x| x % 2 == 0)   // garde les pairs
    .map(|x| x * x)           // élève au carré
    .take(3)                  // les 3 premiers
    .collect();               // [4, 16, 36]
```

Rien n'est calculé avant le `collect()` final : les itérateurs sont **paresseux** et aussi rapides qu'une boucle écrite à la main.

Les plus utiles : `map`, `filter`, `enumerate`, `zip`, `rev`, `skip`, `take`, `chain`, `flat_map`, `take_while`, `peekable`.

### Consommateurs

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

## Créer son itérateur

```rust
struct Compteur { n: u32 }

impl Iterator for Compteur {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.n < 5 { self.n += 1; Some(self.n) } else { None }
    }
}
```

En échange de `next()`, tu obtiens **gratuitement** toutes les autres méthodes !
