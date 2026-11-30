# 🤝 Références et emprunts

Donner sa valeur à chaque appel de fonction, c'est fatigant. On peut la **prêter** : c'est un **emprunt** (borrow), noté `&`.

## Référence immuable : `&T`

```rust
fn longueur(s: &String) -> usize {
    s.len()
}

let nom = String::from("Ferris");
let n = longueur(&nom);   // on prête nom
println!("{nom} : {n}");  // ✅ nom nous appartient toujours
```

La fonction peut **lire**, pas modifier.

## Référence mutable : `&mut T`

```rust
fn ajouter_point(s: &mut String) {
    s.push('.');
}

let mut phrase = String::from("Bonjour");
ajouter_point(&mut phrase);
```

Trois `mut` sont nécessaires : la variable, le type du paramètre et l'appel. C'est explicite : on voit tout de suite qui peut modifier quoi.

## La règle d'or

À un instant donné, tu peux avoir **soit** :

- autant de références `&` que tu veux,
- **soit** une seule référence `&mut`.

```rust
let mut v = vec![1, 2, 3];
let premier = &v[0];     // emprunt en lecture…
v.push(4);               // ❌ E0502 : …pendant une modification !
println!("{premier}");
```

Pourquoi est-ce dangereux ? `push` peut **déplacer** le vecteur en mémoire pour l'agrandir : `premier` pointerait alors vers une zone libérée. En C, c'est un bug classique ; en Rust, ça ne compile pas.

Solution : finir d'utiliser `premier` avant le `push`, ou copier la valeur (`let premier = v[0];`).

## Pas de référence pendante

Une référence ne peut jamais vivre plus longtemps que la donnée qu'elle désigne. Le compilateur le vérifie (on approfondira avec les **lifetimes**).

> 💡 Réflexe Rust : quand une fonction a juste besoin de lire, prends un `&`. Quand elle doit modifier, prends un `&mut`. Prends la valeur seulement si la fonction doit vraiment la garder.
