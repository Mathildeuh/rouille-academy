# 🔑 L'ownership (la possession)

C'est **LE** concept qui rend Rust unique. Il permet de gérer la mémoire **sans ramasse-miettes** (garbage collector) et **sans libération manuelle**, et c'est vérifié à la compilation.

## Les trois règles

1. Chaque valeur a **un propriétaire** (une variable).
2. Il n'y a **qu'un seul propriétaire** à la fois.
3. Quand le propriétaire sort de sa portée (`}`), la valeur est **libérée**.

```rust
{
    let s = String::from("bonjour"); // s possède la chaîne
    // ...
} // s sort de portée : la mémoire est libérée automatiquement
```

## Le déplacement (move)

```rust
let a = String::from("Ferris");
let b = a;              // la possession passe de a à b
println!("{a}");        // ❌ E0382 : borrow of moved value: `a`
```

Pourquoi ? Si `a` et `b` possédaient tous deux la chaîne, elle serait libérée **deux fois**. Rust l'empêche en invalidant `a`.

Passer une valeur à une fonction la déplace aussi :

```rust
fn afficher(s: String) { println!("{s}"); }

let nom = String::from("Ferris");
afficher(nom);
afficher(nom); // ❌ nom a déjà été donné
```

## Les solutions

1. **Cloner** (copie profonde, coûte de la mémoire) : `afficher(nom.clone());`
2. **Rendre la valeur** : la fonction la renvoie à la fin.
3. **Emprunter** avec `&` (chapitre suivant) : la meilleure solution la plupart du temps.

## `Copy` : les types simples

Les entiers, flottants, `bool`, `char` et les tuples de ces types sont **copiés** au lieu d'être déplacés :

```rust
let x = 5;
let y = x;
println!("{x} {y}"); // ✅ x est toujours valide
```

Une struct peut devenir `Copy` avec `#[derive(Clone, Copy)]`, si tous ses champs sont `Copy` (pas de `String` ni de `Vec` dedans !).

> 💡 Ne te décourage pas : tout le monde « se bat » contre le borrow checker au début. Lis ses messages : ils expliquent précisément le problème, et ils proposent souvent la correction.
