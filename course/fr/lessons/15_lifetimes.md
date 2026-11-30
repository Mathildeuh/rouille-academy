# ⏳ Les lifetimes (durées de vie)

Les lifetimes sont la partie la plus redoutée de Rust… à tort. Elles **ne changent rien** à l'exécution : ce sont juste des **étiquettes** qui aident le compilateur à vérifier qu'aucune référence ne survit à sa donnée.

## Le problème

```rust
fn le_plus_long(x: &str, y: &str) -> &str {   // ❌ E0106
    if x.len() > y.len() { x } else { y }
}
```

Le résultat est-il lié à `x` ou à `y` ? Rust ne peut pas le deviner, donc il ne peut pas vérifier que l'appelant l'utilise correctement.

## La solution : une annotation

```rust
fn le_plus_long<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

Lecture : « pour une durée `'a`, si x et y vivent au moins `'a`, le résultat vit aussi `'a` ». Concrètement : le résultat est valide tant que **les deux** arguments le sont.

```rust
let a = String::from("long texte");
let resultat;
{
    let b = String::from("court");
    resultat = le_plus_long(&a, &b);
} // b est détruit ici…
println!("{resultat}"); // ❌ …donc resultat pourrait pointer dans le vide
```

## Les règles d'élision

La plupart du temps, tu n'écris **rien** car Rust applique trois règles :

1. chaque référence en paramètre reçoit sa propre lifetime ;
2. s'il n'y a **qu'une** référence en entrée, la sortie prend sa lifetime ;
3. si l'un des paramètres est `&self`, la sortie prend la lifetime de `self`.

```rust
fn premier_mot(s: &str) -> &str { ... }   // OK grâce à la règle 2
```

## Structs contenant des références

```rust
struct Extrait<'a> {
    texte: &'a str,
}

impl<'a> Extrait<'a> {
    fn texte(&self) -> &'a str { self.texte }
}
```

« Un `Extrait` ne peut pas vivre plus longtemps que le texte qu'il cite. »

## `'static`

`'static` signifie « valide pendant tout le programme ». Les littéraux de chaîne le sont : `let s: &'static str = "bonjour";`

> 💡 Si tu te bats avec les lifetimes, demande-toi d'abord : « est-ce que je dois vraiment renvoyer une référence ? » Renvoyer une valeur possédée (`String`) est souvent la solution la plus simple.
