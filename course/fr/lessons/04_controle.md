# 🔀 Contrôle du flux

## `if` / `else`

```rust
if temperature > 30 {
    println!("Il fait chaud");
} else if temperature < 5 {
    println!("Il fait froid");
} else {
    println!("Il fait bon");
}
```

La condition doit être un **`bool`** : `if 1 { }` ne compile pas (pas de conversion magique).

### `if` est une expression

```rust
let parite = if n % 2 == 0 { "pair" } else { "impair" };
```

Toutes les branches doivent alors renvoyer le **même type**, et le `else` devient obligatoire (sinon que vaudrait l'expression ?).

## Les boucles

### `for` : la plus utilisée

```rust
for i in 1..=5 {      // 1, 2, 3, 4, 5  (..= inclut la fin)
    println!("{i}");
}
for i in 0..3 { }     // 0, 1, 2        (.. exclut la fin)
for fruit in ["pomme", "kiwi"] { }
```

### `while` : tant que…

```rust
let mut n = 10;
while n > 0 {
    n -= 3;
}
```

### `loop` : à l'infini (jusqu'à `break`)

```rust
let mut essais = 0;
let resultat = loop {
    essais += 1;
    if essais == 3 {
        break essais * 10;   // la boucle vaut 30
    }
};
```

`break valeur` fait de `loop` une expression : pratique pour « réessayer jusqu'à ce que ça marche ».

`continue` passe directement au tour suivant.

## Les étiquettes de boucle

Pour sortir d'une boucle extérieure depuis une boucle intérieure :

```rust
'externe: for x in 0..10 {
    for y in 0..10 {
        if x * y == 42 {
            break 'externe;
        }
    }
}
```

> 💡 `match`, le super-`if` de Rust, arrive au chapitre 9.
