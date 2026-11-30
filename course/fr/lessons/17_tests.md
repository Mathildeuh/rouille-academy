# ✅ Écrire des tests

Les tests sont intégrés à Rust et à Cargo : aucun outil à installer.

## Tests unitaires

On les place dans le même fichier, dans un module `tests` compilé seulement pour les tests :

```rust
fn ajouter(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]
mod tests {
    use super::*;   // accès au code du module parent

    #[test]
    fn additionne() {
        assert_eq!(ajouter(2, 2), 4);
    }
}
```

Lance-les avec `cargo test`. (C'est ce que fait `cargo rouille` pour vérifier tes exercices !)

## Les assertions

```rust
assert!(condition);
assert!(x > 0, "x devrait être positif, il vaut {x}");  // message personnalisé
assert_eq!(gauche, droite);
assert_ne!(gauche, droite);
```

En cas d'échec, `assert_eq!` affiche les deux valeurs (`left` et `right`) : lis-les bien, elles disent tout.

## Tester une panique

```rust
#[test]
#[should_panic(expected = "zéro")]
fn division_par_zero() {
    diviser(1, 0);
}
```

## Tests qui renvoient `Result`

```rust
#[test]
fn parse() -> Result<(), String> {
    let n: i32 = "42".parse().map_err(|e| format!("{e}"))?;
    assert_eq!(n, 42);
    Ok(())
}
```

## Tests d'intégration

Dans le dossier `tests/` à la racine d'une crate bibliothèque : chaque fichier est une crate séparée qui utilise ta bibliothèque **comme un utilisateur extérieur**, via son API publique.

```
projets/calculatrice/
├── src/lib.rs
└── tests/
    ├── etape1.rs    use calculatrice::tokeniser;
    └── etape2.rs
```

## Commandes utiles

```
cargo test                    tous les tests
cargo test nom                seulement ceux dont le nom contient « nom »
cargo test -- --nocapture     affiche les println! des tests
cargo test -- --ignored       lance les tests marqués #[ignore]
```

> 💡 Le TDD (Test Driven Development) : écrire le test d'abord, le voir échouer, puis écrire le code. C'est exactement comme ça que fonctionne Rouille Academy !
