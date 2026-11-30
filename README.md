# 🦀 Rouille Academy

**Apprendre Rust en jouant.** 👉 **[Essayer en ligne, sans rien installer](https://mathildeuh.github.io/rouille-academy/)**

🇬🇧 *Also in English: [README.en.md](README.en.md).*

Un parcours complet de 20 chapitres et 3 mini-projets, avec des défis chronométrés, des quiz, de l'XP, des niveaux et des badges. Ferris, ton coach, t'explique chaque erreur du compilateur en français (ou en anglais), directement dans VS Code.

```
git clone https://github.com/Mathildeuh/rouille-academy.git
cd rouille-academy
cargo rouille watch
```

Il faut seulement [Rust](https://rustup.rs) (1.85 ou plus récent) et git. Pas de Node, pas de dépendance à télécharger : l'outil `rouille` est écrit en Rust pur, avec la seule bibliothèque standard.

---

## 🎮 Trois façons d'apprendre

### 1. Dans VS Code (recommandé)

```
cargo rouille vscode
```

Cette commande construit et installe l'extension **Rouille Academy**. Recharge ensuite VS Code et ouvre ce dossier. Tu obtiens :

- **le parcours** dans la barre latérale : chapitres, leçons, exercices, défis ;
- **une vérification à chaque sauvegarde** (Ctrl+S) : les erreurs sont soulignées et Ferris les explique en français ;
- **des corrections rapides** (💡 ou Ctrl+.) : appliquer la suggestion du compilateur, ou lire l'explication de l'erreur ;
- **le coach** : il repère en direct les habitudes peu idiomatiques (`unwrap()` partout, `&String` en paramètre, `.len() == 0`…) et propose la version idiomatique ;
- **des boutons au-dessus du code** : ▶ Vérifier · 💡 Indice · 📖 Leçon · 🔑 Solution ;
- **ton niveau, ton XP et ta série de jours** dans la barre d'état ;
- **la connexion GitHub ou Discord** (si les comptes sont activés) : ta progression VS Code et celle du site en ligne se synchronisent, sans lancer le site en local.

Raccourcis : `Ctrl+Alt+Entrée` pour vérifier, `Ctrl+Alt+H` pour un indice.

> L'extension [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer) est recommandée en complément : VS Code te la proposera à l'ouverture du dossier.

### 2. Sur le site

```
cargo rouille site
```

Le site s'ouvre dans ton navigateur, en local uniquement. Le parcours y prend la forme d'une **carte de jeu** : chaque exercice est un niveau sur le chemin, à valider pour avancer.

- ⭐ **3 étoiles** par exercice réussi sans indice, 2 sinon ; les quiz en donnent selon ton score.
- 🏆 Un **écran de victoire** à chaque niveau : étoiles, XP gagnée, barre de niveau.
- ⏱️ Les **défis chronométrés**, chacun avec un énoncé complet (but, exemples, indice).
- 🧪 Un **playground** pour tester du code, un dictionnaire des erreurs et ton profil avec tes badges.

Le même site est publié sur **GitHub Pages** (la CI s'en charge) pour apprendre **sans rien installer** : leçons, quiz, exercices, mini-projets et défis. Le code y est vérifié par le [Playground Rust officiel](https://play.rust-lang.org). Les tests des exercices y sont affichés mais verrouillés, pour qu'on ne puisse pas les contourner. Les mini-projets aussi : ton fichier et les tests de l'étape sont réunis puis vérifiés de la même façon. La progression (XP, niveau, série, étoiles, badges) reste enregistrée dans le navigateur.

- **Compte, facultatif** : une connexion GitHub ou Discord sauvegarde ta progression et la partage avec l'extension VS Code. Tu choisis un pseudo à la première connexion, et tu peux supprimer ton compte à tout moment depuis ton profil. Détails : [docs/COMPTES.md](docs/COMPTES.md).
- **Passer à VS Code** : le bouton « Ouvrir dans VS Code » d'un exercice récupère le projet et l'ouvre au bon endroit. L'extension se télécharge depuis le site (fichier `.vsix`).

### 3. Dans le terminal

```
cargo rouille watch      # mode guidé : re-vérifie à chaque sauvegarde
cargo rouille list       # le parcours et ta progression
cargo rouille hint       # un indice pour l'exercice en cours
cargo rouille quiz       # quiz du chapitre
cargo rouille defi       # défis chronométrés
cargo rouille stats      # niveau, XP, badges
cargo rouille help       # toutes les commandes
```

Les commandes existent aussi en français : `suivre`, `liste`, `indice`, `profil`, `défi`, `aide`…

---

## 🌍 Langues

Tout le cours existe en **français** et en **anglais** : leçons, quiz, énoncés des défis, explications d'erreurs, interface et commentaires des exercices.

```
cargo rouille lang en    # passer en anglais
cargo rouille lang fr    # revenir en français
```

Les exercices que tu n'as pas encore commencés changent de langue ; ceux que tu as modifiés ne bougent pas. Sur le site, le bouton de langue est en haut à droite de chaque page. Les noms des fonctions et des variables restent en français dans les deux versions : le code est le même pour tout le monde.

---

## 🗺️ Le parcours

| # | Chapitre | # | Chapitre |
|---|---|---|---|
| 1 | 📦 Variables et mutabilité | 11 | 🚨 Gestion des erreurs |
| 2 | 🔢 Types de base | 12 | 🗂️ Modules |
| 3 | 🧩 Fonctions et expressions | 13 | 🧬 Traits |
| 4 | 🔀 Contrôle du flux | 14 | 🧪 Génériques |
| 5 | 🔑 Ownership | 15 | ⏳ Lifetimes |
| 6 | 🤝 Références et emprunts | 16 | 🔁 Closures et itérateurs |
| 7 | ✂️ Chaînes et tranches | 17 | ✅ Tests |
| 8 | 🏗️ Structs | 18 | 🧠 Pointeurs intelligents |
| 9 | 🎭 Enums, match et Option | 19 | 🧵 Concurrence |
| 10 | 📚 Collections | 20 | ✨ Macros |

Trois **mini-projets** en trois étapes complètent le parcours : 🧮 une calculatrice (tokenizer et parseur), ✅ un gestionnaire de tâches (avec sauvegarde) et ⚔️ le moteur d'un jeu de rôle. Il y a aussi **10 défis chronométrés** : FizzBuzz, chiffre de César, chiffres romains…

### Comment ça marche

Chaque exercice est un fichier Rust **cassé exprès** : soit il ne compile pas, soit ses tests échouent. Lis la leçon, corrige le fichier et sauvegarde. Quand tout passe, tu gagnes de l'XP et tu passes à l'exercice suivant.

- ⭐ Chaque exercice rapporte `difficulté × 10` XP, un peu moins si tu as demandé un indice, presque rien si tu as regardé la solution.
- 🔥 Pratiquer plusieurs jours d'affilée allonge ta série.
- 🏅 17 badges sont à débloquer.
- ↩️ `cargo rouille reset <id>` remet un exercice dans son état d'origine.

Ta progression est enregistrée dans `.rouille/progress.json`. Ce fichier est ignoré par git : chacun garde la sienne.

---

## 📁 Organisation du dépôt

```
course/fr/          le contenu : course.json, leçons, défis, explications d'erreurs, règles du coach, textes de l'interface
course/en/          la version anglaise (mêmes fichiers, plus les exercices commentés en anglais)
exercises/          les exercices à corriger (un fichier = un exercice)
projets/            les mini-projets (tests par étape dans tests/)
solutions/          les solutions (vérifiées par la CI)
rouille/            l'outil en ligne de commande (Rust, zéro dépendance)
site/               le site (HTML/CSS/JS sans framework)
vscode-extension/   l'extension VS Code (JavaScript sans dépendance)
```

## 🤝 Contribuer

Ajouter un exercice, un défi, une explication d'erreur ou une traduction : tout est décrit dans [CONTRIBUTING.md](CONTRIBUTING.md). Une seule commande vérifie que tout est cohérent :

```
cargo rouille selftest
```

## 🔒 Sécurité

Une faille ? Signale-la en privé, sans ticket public : voir [SECURITY.md](SECURITY.md). Le même fichier décrit ce qui protège le site, la CLI et l'extension, et les tests qui le vérifient.

## 📜 Licence

[MIT](LICENSE). Ferris le crabe est la mascotte non officielle de Rust, dans le domaine public.
