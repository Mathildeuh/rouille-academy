# Contribuer à Rouille Academy

🇬🇧 *English version: [CONTRIBUTING.en.md](CONTRIBUTING.en.md).*

Merci ! 🦀 Toutes les contributions sont bienvenues : coquilles, nouveaux exercices, meilleures explications, traductions.

## La règle d'or

Avant d'ouvrir une pull request, lance :

```
cargo rouille selftest
```

Le selftest vérifie que :

- chaque exercice, leçon, indice, quiz et défi référencé dans `course.json` existe et est valide ;
- les `Cargo.toml` générés sont à jour (sinon, lance `cargo rouille sync`) ;
- chaque clé de texte utilisée par la CLI, le site ou l'extension existe dans `ui.json` ;
- chaque traduction correspond au cours en français (voir [Traduire](#traduire)) ;
- **toutes les solutions passent leurs tests** ;
- **aucun exercice ne passe déjà dans son état initial**.

La CI lance la même commande sous Linux, macOS et Windows.

`cargo rouille selftest --quick` saute la dernière étape, la plus longue.

## Ajouter un exercice

1. **Écris l'exercice** dans `exercises/NN_chapitre/nom.rs`. Il doit échouer au départ : erreur de compilation ou test qui échoue.
   - Le nom du fichier sert d'identifiant et doit être unique.
   - Commence par un commentaire qui explique le but.
   - Mets les tests dans `#[cfg(test)] mod tests`.
   - Ne fais jamais boucler un exercice indéfiniment dans son état initial, car les tests ont un délai de 30 s.
2. **Écris la solution** dans `solutions/NN_chapitre/nom.rs` (même chemin, sans le préfixe `exercises/`), avec exactement les mêmes tests.
3. **Déclare l'exercice** dans `course/fr/course.json` (et `course/en/course.json`), dans la liste `exercises` du chapitre :
   ```json
   { "id": "nom", "title": "Titre court", "file": "exercises/NN_chapitre/nom.rs", "difficulty": 2, "hint": "Un indice qui débloque sans tout donner." }
   ```
   La difficulté va de 1 à 5 et l'XP gagnée vaut difficulté × 10.
4. **Ajoute la version anglaise** dans `course/en/exercises/NN_chapitre/nom.rs` (tout traduit : commentaires, noms, textes et tests) et sa solution dans `course/en/solutions/NN_chapitre/nom.rs`, avec les mêmes tests.
5. **Lance `cargo rouille sync`**, puis **`cargo rouille selftest`**.

## Ajouter une étape de mini-projet

Un projet est une crate de bibliothèque, `projets/<nom>/`.

- Chaque étape a son fichier de tests d'intégration, `tests/etapeN.rs`.
- Une étape déclare la liste **cumulée** des tests à faire passer :

```json
{ "id": "monprojet2", "kind": "step", "package": "monprojet", "tests": ["etape1", "etape2"], "title": "…", "file": "projets/monprojet/src/lib.rs", "difficulty": 3, "hint": "…" }
```

Le squelette `src/lib.rs` doit compiler : utilise `todo!()`. La solution complète va dans `solutions/projets/<nom>/src/lib.rs`, et `sync` génère son `Cargo.toml`.

## Ajouter un défi

1. Écris `course/fr/defis/<id>.rs` : un squelette avec `todo!()` et ses tests, précédé de son énoncé en commentaires (`## Énoncé`, `## Exemples`, `## Piste`).
2. Écris `course/en/defis/<id>.rs` : le même défi traduit (énoncé `## Task`, `## Examples`, `## Hint`, noms et textes du code), et sa solution `course/en/solutions/defis/<id>.rs`.
3. Écris la solution, `solutions/defis/<id>.rs`.
4. Déclare le défi dans la liste `defis` de chaque `course.json` :
   ```json
   { "id": "<id>", "title": "…", "file": "defis/<id>.rs", "time": 300, "difficulty": 2, "description": "…" }
   ```
   `time` est en secondes.

## Ajouter un chapitre

Ajoute un objet dans `chapters` avec `id`, `emoji`, `title`, `summary`, `lesson` (le chemin d'un fichier Markdown dans `course/fr/lessons/`), `exercises` et `quiz`.

Chaque question de quiz a cette forme :

```json
{ "q": "La question ?", "code": "optionnel", "choices": ["A", "B", "C"], "answer": 1, "explain": "Pourquoi B." }
```

`answer` est l'indice, à partir de 0, de la bonne réponse.

## Améliorer les explications d'erreurs

`course/fr/errors.json` associe un code d'erreur (`E0382`, `clippy::needless_return`…) à un `title`, une explication (`explain`) et une piste de correction (`fix`). Ces textes s'affichent dans le terminal, dans VS Code et sur le site.

Les règles du **coach** (conseils en direct dans VS Code) sont dans `course/fr/lints.json` :

- une expression régulière `pattern` ;
- un groupe nommé `hl`, facultatif, pour ne souligner qu'une partie ;
- un `message` ;
- un remplacement `fix`, facultatif.

## Traduire

Tout le texte est dans `course/<langue>/`. Le français (`fr`) est la référence ; l'anglais (`en`) est complet. Pour ajouter une langue :

1. Copie `course/en/` (ou `course/fr/`) vers `course/<langue>/` et traduis `ui.json`, `errors.json`, `lints.json`, `course.json`, les leçons et les énoncés des défis (`defis/`).
2. Garde les mêmes `id`, les mêmes chemins de fichiers et les mêmes réponses de quiz.
3. **Exercices** : `course/<langue>/exercises/…`, `course/<langue>/projets/…` (code et `tests/`) et `course/<langue>/defis/…` sont les exercices traduits. Deux façons de faire :
   - **tout traduire** (comme l'anglais) : commentaires, noms, textes et tests, avec les solutions dans `course/<langue>/solutions/…` (même arborescence que `solutions/`) ;
   - **seulement les commentaires `//`** : le code reste celui du français, et les solutions françaises servent.
4. Lance `ROUILLE_LANG=<langue> cargo rouille selftest`. Pour chaque langue autre que `fr`, il vérifie :
   - toutes les clés de `ui.json` ;
   - les mêmes chapitres, exercices, quiz et défis qu'en français, et que les leçons existent ;
   - si `course/<langue>/solutions/` existe : qu'il y a une solution traduite pour chaque exercice et chaque défi, et les tests traduits des projets ; ces solutions doivent passer leurs tests (`cargo rouille sync` crée leurs `Cargo.toml`) ;
   - sinon : que le code des défis et des exercices traduits est exactement celui de l'original, commentaires et lignes vides mis à part.

Pour changer de langue : `cargo rouille lang <langue>` (ou la variable d'environnement `ROUILLE_LANG`). Les exercices encore intacts sont remplacés par leur version dans la nouvelle langue (avec les tests d'un projet) ; un fichier modifié, même d'un seul commentaire, n'est jamais touché. `cargo rouille reset <id>` remet la version de la langue choisie. Sur le site, la langue se choisit dans l'en-tête ou en bas de page et se retrouve dans la liste `LANGS` de `site/app.js`.

## Travailler sur les outils

| Outil | Où | Comment tester |
|---|---|---|
| CLI | `rouille/` (Rust, std uniquement : merci de ne pas ajouter de dépendance) | `cargo test -p rouille` |
| Site | `site/` (JavaScript sans framework ni étape de build) | `cargo rouille site` |
| Extension | `vscode-extension/` (JavaScript sans dépendance) | `node vscode-extension/test/harness.js` (tests automatiques), puis F5 dans VS Code (« Extension Rouille Academy ») |

Pour construire le `.vsix` sans l'installer : `cargo rouille vscode --no-install`.

## Style

- `cargo fmt -p rouille` pour le Rust (pas un simple `cargo fmt` : il reformaterait aussi les exercices, cassés exprès).
- Des messages bienveillants : on s'adresse à des débutants, en les tutoyant.
- Des exercices courts, avec une seule notion nouvelle à la fois.
