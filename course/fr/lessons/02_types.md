# 🔢 Les types de base

Rust est **statiquement typé** : chaque valeur a un type connu à la compilation. Bonne nouvelle : il le devine souvent pour toi.

## Les entiers

| Signé | Non signé | Taille |
|---|---|---|
| `i8` | `u8` | 8 bits |
| `i32` | `u32` | 32 bits (par défaut : `i32`) |
| `i64` | `u64` | 64 bits |
| `isize` | `usize` | taille d'un pointeur (indices !) |

```rust
let population: u64 = 8_000_000_000; // les _ rendent les grands nombres lisibles
let temperature: i8 = -12;
```

> 💡 Un dépassement (ajouter 1 à un `u8` qui vaut 255) fait **paniquer** le programme en mode debug. Rust ne laisse pas passer les bugs silencieux.

## Les flottants

`f64` (par défaut) et `f32` : `let pi = 3.14159;`

## Pas de conversion automatique !

```rust
let a: u32 = 7;
let b: f64 = 2.0;
let c = a / b;          // ❌ E0277 : cannot divide `u32` by `f64`
let c = a as f64 / b;   // ✅ conversion explicite avec `as`
```

## Booléens et caractères

```rust
let actif: bool = true;
let lettre: char = 'é';   // apostrophes simples
let crabe: char = '🦀';   // un char = un caractère Unicode
```

## Les tuples

Un groupe de valeurs de types variés, de taille fixe :

```rust
let point: (i32, i32) = (3, -4);
let (x, y) = point;        // déstructuration
println!("{}", point.0);   // accès par position
```

Une fonction peut renvoyer plusieurs valeurs grâce à un tuple : `fn min_max(...) -> (i32, i32)`.

## Les tableaux

Taille **fixe**, même type pour tous les éléments :

```rust
let notes: [u32; 3] = [12, 15, 18];
let zeros = [0; 10];      // dix zéros
println!("{}", notes[0]); // indice à partir de 0
```

Un accès hors limites (`notes[10]`) fait paniquer le programme : jamais de lecture mémoire au hasard.

> 💡 Pour une liste qui grandit, on utilisera `Vec<T>` (chapitre Collections).
