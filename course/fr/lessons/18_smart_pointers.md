# 🧠 Les pointeurs intelligents

Un pointeur intelligent est une struct qui se comporte comme une référence, mais avec des **super-pouvoirs** : possession, comptage, vérifications…

## `Box<T>` : sur le tas

```rust
let b = Box::new(5);   // 5 est stocké sur le tas
println!("{}", *b + 1); // * donne accès à la valeur
```

Usages :

- **types récursifs** : leur taille serait infinie sans indirection ;
- grosses données qu'on veut déplacer sans copie ;
- objets trait : `Box<dyn Trait>`.

```rust
enum Liste {
    Element(i32, Box<Liste>),
    Vide,
}
```

## `Rc<T>` : plusieurs propriétaires

**R**eference **C**ounted : un compteur de propriétaires. La valeur est libérée quand le dernier disparaît.

```rust
use std::rc::Rc;

let partage = Rc::new(String::from("donnée commune"));
let a = Rc::clone(&partage);   // ne copie pas la chaîne : compteur +1
let b = Rc::clone(&partage);
println!("{}", Rc::strong_count(&partage)); // 3
```

`Rc` ne donne qu'un accès en **lecture**, et il est réservé à un seul thread.

## `RefCell<T>` : la mutabilité intérieure

Les règles d'emprunt sont vérifiées à l'**exécution** au lieu de la compilation :

```rust
use std::cell::RefCell;

let cellule = RefCell::new(vec![1, 2]);
cellule.borrow_mut().push(3);       // emprunt mutable
println!("{:?}", cellule.borrow()); // emprunt immuable
```

Si tu violes la règle d'or (deux `borrow_mut` en même temps), le programme **panique** au lieu de ne pas compiler.

## Le duo `Rc<RefCell<T>>`

Plusieurs propriétaires **et** modification : typique des graphes ou des états partagés dans une interface.

```rust
let compte = Rc::new(RefCell::new(0));
let copie = Rc::clone(&compte);
*copie.borrow_mut() += 1;
```

## Récapitulatif

| Type | Propriétaires | Modification | Threads |
|---|---|---|---|
| `Box<T>` | 1 | si `mut` | ✅ |
| `Rc<T>` | plusieurs | ❌ | ❌ |
| `RefCell<T>` | 1 | ✅ (vérifié à l'exécution) | ❌ |
| `Arc<T>` | plusieurs | ❌ | ✅ |
| `Mutex<T>` | 1 | ✅ (verrou) | ✅ |
