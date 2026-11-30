# 📦 Variables et mutabilité

Bienvenue ! Dans ce premier chapitre, tu vas apprendre à **ranger des valeurs** dans des variables… et découvrir la première particularité de Rust : par défaut, **rien ne change**.

## Déclarer une variable : `let`

```rust
let age = 8;
let nom = "Ferris";
println!("{nom} a {age} ans");
```

Rust **devine le type** tout seul (ici `i32` et `&str`). On peut aussi l'écrire explicitement :

```rust
let age: u32 = 8;
```

## Immuable par défaut

```rust
let score = 10;
score = 20; // ❌ erreur E0384 : cannot assign twice to immutable variable
```

C'est voulu : une valeur qui ne change pas est plus facile à comprendre et à partager. Quand une variable **doit** changer, on le dit avec `mut` :

```rust
let mut score = 10;
score += 5; // ✅
```

> 💡 Le compilateur te prévient aussi quand tu mets un `mut` inutile. Écoute-le : il est ton meilleur prof.

## Le shadowing (masquage)

On peut redéclarer une variable du même nom. La nouvelle **masque** l'ancienne, et peut même changer de type :

```rust
let saisie = "42";          // &str
let saisie: i32 = saisie.parse().unwrap(); // i32
```

C'est différent de `mut` : on crée une **nouvelle** variable.

## Les constantes : `const`

```rust
const VITESSE_MAX: u32 = 130;
```

- en MAJUSCULES par convention,
- le type est **obligatoire**,
- la valeur doit être connue à la compilation.

## À retenir

| Mot-clé | Modifiable ? | Type obligatoire ? |
|---|---|---|
| `let` | non | non (deviné) |
| `let mut` | oui | non |
| `const` | jamais | oui |

👉 Place aux exercices ! Dans VS Code, sauvegarde le fichier pour le faire vérifier, ou lance `cargo rouille watch` dans un terminal.
