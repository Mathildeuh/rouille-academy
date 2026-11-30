# 🧮 Projet : la calculatrice

Tu vas construire une calculatrice qui comprend des expressions comme `2 * (3 + 4) - 1`. C'est un projet classique qui mobilise les **enums**, les **Result**, la **récursion** et les **itérateurs**.

Le code est dans `projets/calculatrice/src/lib.rs` : c'est une vraie crate bibliothèque. Les tests de chaque étape sont dans `projets/calculatrice/tests/`.

## Étape 1 : le tokenizer

Transformer le texte en une liste de **jetons** :

```
"(3.5*2)-1"  →  [ParenG, Nombre(3.5), Fois, Nombre(2.0), ParenD, Moins, Nombre(1.0)]
```

Méthode : parcours les caractères avec `chars().peekable()`. `peek()` regarde le caractère suivant **sans le consommer** : idéal pour lire un nombre de plusieurs chiffres.

```rust
let mut chars = expr.chars().peekable();
while let Some(&c) = chars.peek() {
    match c {
        ' ' => { chars.next(); }
        '0'..='9' | '.' => { /* accumuler les chiffres */ }
        '+' => { jetons.push(Jeton::Plus); chars.next(); }
        // ...
        autre => return Err(CalcErreur::CaractereInconnu(autre)),
    }
}
```

## Étape 2 : l'évaluation par descente récursive

Le défi : `2 + 3 * 4` vaut 14, pas 20. Les priorités se traduisent par une **grammaire** :

```
expression := terme   (('+' | '-') terme)*
terme      := facteur (('*' | '/') facteur)*
facteur    := Nombre | '-' facteur | '(' expression ')'
```

Chaque ligne devient une méthode du `Parseur`. Par exemple :

```rust
fn expression(&mut self) -> Result<f64, CalcErreur> {
    let mut valeur = self.terme()?;
    loop {
        match self.courant() {
            Some(Jeton::Plus) => { self.avancer(); valeur += self.terme()?; }
            Some(Jeton::Moins) => { self.avancer(); valeur -= self.terme()?; }
            _ => return Ok(valeur),
        }
    }
}
```

`terme` a exactement la même forme avec `*` et `/`. `facteur` lit un nombre, un moins unaire (en s'appelant lui-même) ou une parenthèse (en rappelant `expression` : c'est là que la récursion opère).

Enfin, `evaluer` tokenise, crée le parseur, appelle `expression()` et vérifie qu'il ne reste **aucun** jeton.

## Étape 3 : des erreurs propres

- division par zéro → `DivisionParZero` (vérifie le diviseur dans `terme`),
- `(1 + 2` → `ParentheseManquante`,
- `1 +`, `1 2`, `""` → `ExpressionInvalide`,
- et des messages lisibles grâce à `impl Display`.

> 🏁 Bonus une fois terminé : ajoute l'opérateur puissance `^` (plus prioritaire que `*`), ou des variables (`x = 3`, puis `x * 2`) avec une `HashMap`.
