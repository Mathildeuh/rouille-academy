# 🔎 Saison 2 : mini-grep

Le cours est fini, place aux projets ouverts. Le premier : un petit `grep`, l'outil qui cherche un motif dans un texte. C'est le projet du chapitre 12 du Rust Book, refait à ta façon, étape par étape.

Code : `projets/minigrep/src/lib.rs`, tests : `projets/minigrep/tests/`.

## Étape 1 : chercher

`chercher(motif, texte)` renvoie les lignes qui contiennent le motif, avec leur numéro (à partir de 1). Les lignes renvoyées **empruntent** le texte : la durée de vie `'a` dit au compilateur que le résultat vit aussi longtemps que `texte`, pas que `motif`.

```rust
texte.lines().enumerate()   // (0, "première ligne"), (1, …)
```

Pour `chercher_sans_casse`, compare des versions en minuscules (`to_lowercase()`), mais renvoie la ligne d'origine.

## Étape 2 : les options

`Config::depuis_args(&["-i", "-n", "rust"])` lit les arguments comme le ferait un vrai programme. Les options se regroupent (`-in`), une option inconnue est une erreur, et il faut un motif, un seul.

Une `enum` pour les erreurs, et `?` ou `ok_or` pour les faire remonter :

```rust
config.motif = motif.ok_or(ErreurConfig::MotifManquant)?;
```

## Étape 3 : le résultat

`executer(&config, texte)` produit ce que la commande affiche : les lignes retenues (`-v` inverse le choix), précédées de leur numéro avec `-n`, ou seulement leur nombre avec `-c`.

> 🏁 Bonus : le vrai programme. Dans `src/main.rs`, lis `std::env::args()`, ouvre le fichier avec `std::fs::read_to_string`, affiche `executer(...)` et, en cas d'erreur, un message sur `eprintln!` avec un code de sortie non nul.
