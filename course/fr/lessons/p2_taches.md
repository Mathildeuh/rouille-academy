# ✅ Projet : le gestionnaire de tâches

Une bibliothèque de « todo list » complète : ajout, priorités, recherche, sauvegarde. C'est le genre de code qu'on écrit tous les jours dans de vraies applications.

Code : `projets/taches/src/lib.rs`, tests : `projets/taches/tests/`.

## Étape 1 : les opérations de base

La struct `ListeTaches` contient un `Vec<Tache>` et le prochain identifiant à attribuer.

- `ajouter` crée la tâche et **incrémente** `prochain_id` (les ids ne sont jamais réutilisés, même après suppression) ;
- `get` : `self.taches.iter().find(|t| t.id == id)` ;
- `terminer` a besoin d'une référence **mutable** : `iter_mut().find(...)`, puis `ok_or(TacheErreur::Introuvable(id))?` pour transformer l'`Option` en `Result` ;
- `supprimer` : trouve la position avec `position(...)`, puis `self.taches.remove(pos)`.

## Étape 2 : trier et filtrer

`Priorite` dérive `PartialOrd` et `Ord` : l'ordre de déclaration des variantes (`Basse < Normale < Haute`) sert à comparer.

```rust
v.sort_by(|a, b| b.priorite.cmp(&a.priorite).then(a.id.cmp(&b.id)));
```

`b.cmp(a)` donne l'ordre **décroissant**, et `.then(...)` départage les égalités.

Pour la recherche sans casse : passe titre et mot en minuscules avec `to_lowercase()`.

## Étape 3 : sauvegarder et recharger

Format texte d'une ligne par tâche : `id|fait|priorite|titre`.

- `vers_texte` : un `format!` par tâche, ajouté à une `String` ;
- `depuis_texte` : `lines().enumerate()`, puis `splitn(4, '|')`, qui découpe en **4 morceaux au maximum**. Le titre peut donc contenir des `|` !
- chaque morceau invalide produit `LigneInvalide(numéro)` (en comptant à partir de 1).

> 💡 La syntaxe `let ... else` est parfaite ici :
> `let (Some(a), Some(b)) = (it.next(), it.next()) else { return Err(...) };`

> 🏁 Bonus : ajoute une date d'échéance, ou crée un binaire `src/main.rs` qui utilise ta bibliothèque pour gérer un vrai fichier `taches.txt` depuis le terminal (`std::env::args`, `std::fs`).
