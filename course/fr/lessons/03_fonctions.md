# 🧩 Fonctions et expressions

## Déclarer une fonction

```rust
fn ajouter(a: i32, b: i32) -> i32 {
    a + b
}
```

- les **types des paramètres sont obligatoires** : la signature est un contrat ;
- `-> i32` indique le type renvoyé ;
- les noms s'écrivent en `snake_case`.

## La dernière expression est renvoyée

Remarque l'absence de `;` après `a + b` : c'est une **expression**, et la dernière expression d'un bloc en est la valeur.

```rust
fn double(x: i32) -> i32 {
    x * 2      // ✅ renvoyé
}

fn double_casse(x: i32) -> i32 {
    x * 2;     // ❌ E0308 : le ; transforme l'expression en instruction, qui vaut ()
}
```

On peut aussi utiliser `return x;` pour sortir plus tôt, mais en fin de fonction on écrit simplement la valeur.

## Tout (ou presque) est expression

Un bloc `{ }` vaut sa dernière ligne :

```rust
let y = {
    let x = 3;
    x * x + 1
}; // y vaut 10
```

Ça marche aussi avec `if` et `match` (prochains chapitres) : c'est une des idées clés de Rust.

## Afficher : `println!`

```rust
let nom = "Ferris";
println!("Bonjour {nom} !");          // variable directement dans les {}
println!("{} + {} = {}", 2, 3, 2 + 3);
println!("{:.2}", 3.14159);            // 2 décimales : 3.14
println!("{:?}", (1, "deux"));         // affichage de débogage
```

> 💡 `println!` finit par `!` : c'est une **macro**, pas une fonction. Tu sauras en écrire au chapitre 20 !
