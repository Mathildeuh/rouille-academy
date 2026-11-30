# 🦀 Rouille Academy

**Learn Rust by playing.** 👉 **[Try it online, nothing to install](https://mathildeuh.github.io/rouille-academy/)** (press *English* at the top right)

🇫🇷 *Version française : [README.md](README.md).*

A full path of 20 chapters and 3 mini-projects, with timed challenges, quizzes, XP, levels and badges. Ferris, your coach, explains every compiler error in plain English (or French), right inside VS Code.

```
git clone https://github.com/Mathildeuh/rouille-academy.git
cd rouille-academy
cargo rouille lang en
cargo rouille watch
```

All you need is [Rust](https://rustup.rs) (1.85 or newer) and git. No Node, no dependency to download: the `rouille` tool is written in pure Rust, using only the standard library.

> "Rouille" is French for "rust". The course was written in French first, but this English version is fully in English: the code of the exercises (names, strings, tests), comments, lessons, quizzes, hints and error explanations. Only file and folder names stay French.

---

## 🎮 Three ways to learn

### 1. In VS Code (recommended)

```
cargo rouille vscode
```

This command builds and installs the **Rouille Academy** extension. Then reload VS Code and open this folder. You get:

- **the path** in the sidebar: chapters, lessons, exercises, challenges;
- **a check on every save** (Ctrl+S): errors are underlined and Ferris explains them;
- **quick fixes** (💡 or Ctrl+.): apply the compiler's suggestion, or read the explanation of the error;
- **the coach**: it spots non-idiomatic habits as you type (`unwrap()` everywhere, `&String` as a parameter, `.len() == 0`…) and suggests the idiomatic version;
- **buttons above the code**: ▶ Check · 💡 Hint · 📖 Lesson · 🔑 Solution;
- **your level, XP and day streak** in the status bar;
- **GitHub or Discord sign-in** (if accounts are enabled): your VS Code progress and the online site's progress stay in sync, without running the site locally.

Shortcuts: `Ctrl+Alt+Enter` to check, `Ctrl+Alt+H` for a hint.

> The [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer) extension is recommended too: VS Code will suggest it when you open the folder.

### 2. On the website

```
cargo rouille site
```

The site opens in your browser, locally only. The path is shown as a **game map**: each exercise is a level on the trail, to clear before moving on.

- ⭐ **3 stars** for an exercise solved without a hint, 2 otherwise; quizzes give stars based on your score.
- 🏆 A **victory screen** for each level: stars, XP earned, level bar.
- ⏱️ **Timed challenges**, each with a full statement (task, examples, hint).
- 🧪 A **playground** to try code, an error dictionary and your profile with your badges.

The same site is published on **GitHub Pages** (CI takes care of it) so you can learn **without installing anything**: lessons, quizzes, exercises, mini-projects and challenges. Code is checked by the [official Rust Playground](https://play.rust-lang.org). Exercise tests are shown but locked, so they can't be bypassed. Mini-projects too: your file and the step's tests are put together and checked the same way. Your progress (XP, level, streak, stars, badges) is saved in the browser.

- **Account, optional**: a GitHub or Discord sign-in saves your progress and shares it with the VS Code extension. You pick a username the first time you sign in, and you can delete your account at any time from your profile. Details: [docs/ACCOUNTS.md](docs/ACCOUNTS.md).
- **Move to VS Code**: an exercise's "Open in VS Code" button fetches the project and opens it at the right place. The extension can be downloaded from the site (`.vsix` file).

### 3. In the terminal

```
cargo rouille watch      # guided mode: checks again on every save
cargo rouille list       # the path and your progress
cargo rouille hint       # a hint for the current exercise
cargo rouille quiz       # chapter quiz
cargo rouille defi       # timed challenges
cargo rouille stats      # level, XP, badges
cargo rouille help       # every command
```

---

## 🌍 Languages

The whole course exists in **French** and **English**: lessons, quizzes, challenge statements, error explanations, interface and exercise comments.

```
cargo rouille lang en    # switch to English
cargo rouille lang fr    # back to French
```

Exercises you haven't started yet switch language; the ones you've edited don't change. On the website, the language button is at the top right of every page.

---

## 🗺️ The path

| # | Chapter | # | Chapter |
|---|---|---|---|
| 1 | 📦 Variables and mutability | 11 | 🚨 Error handling |
| 2 | 🔢 Basic types | 12 | 🗂️ Modules and organisation |
| 3 | 🧩 Functions and expressions | 13 | 🧬 Traits |
| 4 | 🔀 Control flow | 14 | 🧪 Generics |
| 5 | 🔑 Ownership | 15 | ⏳ Lifetimes |
| 6 | 🤝 References and borrowing | 16 | 🔁 Closures and iterators |
| 7 | ✂️ Strings and slices | 17 | ✅ Writing tests |
| 8 | 🏗️ Structs | 18 | 🧠 Smart pointers |
| 9 | 🎭 Enums, match and Option | 19 | 🧵 Fearless concurrency |
| 10 | 📚 Collections | 20 | ✨ Macros |

Three **mini-projects** in three steps round off the path: 🧮 a calculator (tokenizer and parser), ✅ a task manager (with saving) and ⚔️ the engine of a role-playing game. There are also **10 timed challenges**: FizzBuzz, Caesar cipher, Roman numerals…

### How it works

Each exercise is a Rust file **broken on purpose**: either it doesn't compile, or its tests fail. Read the lesson, fix the file and save. When everything passes, you earn XP and move on to the next exercise.

- ⭐ Each exercise is worth `difficulty × 10` XP, a bit less if you asked for a hint, almost nothing if you looked at the solution.
- 🔥 Practising several days in a row grows your streak.
- 🏅 17 badges to unlock.
- ↩️ `cargo rouille reset <id>` puts an exercise back in its original state.

Your progress is saved in `.rouille/progress.json`. Git ignores this file: everyone keeps their own.

---

## 📁 Repository layout

```
course/fr/          the content: course.json, lessons, challenges, error explanations, coach rules, interface texts
course/en/          the English version (same files, plus the exercises with English comments)
exercises/          the exercises to fix (one file = one exercise)
projets/            the mini-projects (tests for each step in tests/)
solutions/          the solutions (checked by CI)
rouille/            the command-line tool (Rust, zero dependencies)
site/               the website (HTML/CSS/JS, no framework)
vscode-extension/   the VS Code extension (JavaScript, no dependencies)
```

## 🤝 Contributing

Adding an exercise, a challenge, an error explanation or a translation is described in [CONTRIBUTING.en.md](CONTRIBUTING.en.md). One command checks that everything is consistent:

```
cargo rouille selftest
```

## 🔒 Security

Found a vulnerability? Report it privately, not in a public issue: see [SECURITY.md](SECURITY.md#security-policy). The same file describes what protects the site, the CLI and the extension, and the tests that check it.

## 📜 License

[MIT](LICENSE). Ferris the crab is Rust's unofficial mascot, in the public domain.
