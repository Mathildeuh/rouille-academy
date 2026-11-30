# ✂️ Chaînes et tranches

## `String` et `&str`

Rust a deux types de chaînes principaux :

| | `String` | `&str` |
|---|---|---|
| Possède le texte ? | oui (sur le tas) | non, c'est une vue |
| Modifiable ? | oui (si `mut`) | non |
| Exemple | `String::from("abc")` | `"abc"` (littéral) |

```rust
let mut s = String::from("Bonjour");
s.push_str(", Ferris");
let vue: &str = &s;          // une String se prête en &str
let mot: &str = &s[0..7];    // une tranche : "Bonjour"
```

> 💡 Pour les paramètres, préfère `&str` : il accepte à la fois `&String` et les littéraux. Le coach de l'extension te le rappellera !

## Construire des chaînes

```rust
let prenom = "Ferris";
let s1 = format!("Salut {prenom} !");   // le plus pratique
let s2 = String::from("a") + "b";       // String + &str
let s3 = "texte".to_string();
```

## Les tranches (slices)

Une tranche est une vue sur une **partie** d'une collection, sans copie :

```rust
let nombres = [10, 20, 30, 40, 50];
let milieu: &[i32] = &nombres[1..4];  // [20, 30, 40]
let debut = &nombres[..2];            // [10, 20]
let fin = &nombres[3..];              // [40, 50]
```

`&[T]` accepte un tableau, un `Vec<T>`, ou un morceau d'eux : c'est le type idéal pour les paramètres.

## Unicode : attention aux indices !

Une `String` est encodée en **UTF-8** : « é » prend 2 octets, « 🦀 » en prend 4. Donc :

```rust
let s = "été";
// s[0]      ❌ interdit : un indice d'octet ne donne pas forcément un caractère
s.len();           // 5 (octets !)
s.chars().count(); // 3 (caractères)
for c in s.chars() { /* é, t, é */ }
```

Méthodes utiles : `split_whitespace()`, `trim()`, `to_uppercase()`, `contains()`, `find()`, `replace()`, `starts_with()`, `split(',')`, `lines()`.
