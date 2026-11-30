# Contributing to Rouille Academy

🇫🇷 *Version française : [CONTRIBUTING.md](CONTRIBUTING.md).*

Thank you! 🦀 Every contribution is welcome: typos, new exercises, better explanations, translations.

> The course was written in French first, and French (`course/fr/`) stays the reference: exercise code, file names and identifiers are French. You can contribute in English all the same; just keep both languages in step (see [Translating](#translating)).

## The golden rule

Before opening a pull request, run:

```
cargo rouille selftest
```

The selftest checks that:

- every exercise, lesson, hint, quiz and challenge listed in `course.json` exists and is valid;
- the generated `Cargo.toml` files are up to date (otherwise, run `cargo rouille sync`);
- every text key used by the CLI, the site or the extension exists in `ui.json`;
- every translation matches the French course (see [Translating](#translating));
- **every solution passes its tests**;
- **no exercise already passes in its starting state**.

CI runs the same command on Linux, macOS and Windows.

`cargo rouille selftest --quick` skips the last step, the longest one.

## Adding an exercise

1. **Write the exercise** in `exercises/NN_chapter/name.rs`. It must fail at first: a compile error or a failing test.
   - The file name is the exercise's id and must be unique.
   - Start with a comment that explains the goal.
   - Put the tests in `#[cfg(test)] mod tests`.
   - Never let an exercise loop forever in its starting state: tests time out after 30 s.
2. **Write the solution** in `solutions/NN_chapter/name.rs` (same path, without the `exercises/` prefix), with exactly the same tests.
3. **Declare the exercise** in `course/fr/course.json` (and `course/en/course.json`), in the chapter's `exercises` list:
   ```json
   { "id": "name", "title": "Short title", "file": "exercises/NN_chapter/name.rs", "difficulty": 2, "hint": "A hint that unblocks without giving everything away." }
   ```
   Difficulty goes from 1 to 5, and the XP earned is difficulty × 10.
4. **Add the English copy** in `course/en/exercises/NN_chapter/name.rs`: the same file, with only the `//` comments translated.
5. **Run `cargo rouille sync`**, then **`cargo rouille selftest`**.

## Adding a mini-project step

A project is a library crate, `projets/<name>/`.

- Each step has its own integration test file, `tests/etapeN.rs`.
- A step lists the **cumulative** tests to pass:

```json
{ "id": "myproject2", "kind": "step", "package": "myproject", "tests": ["etape1", "etape2"], "title": "…", "file": "projets/myproject/src/lib.rs", "difficulty": 3, "hint": "…" }
```

The `src/lib.rs` skeleton must compile: use `todo!()`. The full solution goes in `solutions/projets/<name>/src/lib.rs`, and `sync` generates its `Cargo.toml`.

## Adding a challenge

1. Write `course/fr/defis/<id>.rs`: a skeleton with `todo!()` and its tests, starting with its statement in comments (`## Énoncé`, `## Exemples`, `## Piste`).
2. Write `course/en/defis/<id>.rs`: the same code, with the statement in English (`## Task`, `## Examples`, `## Hint`).
3. Write the solution, `solutions/defis/<id>.rs`.
4. Declare the challenge in the `defis` list of each `course.json`:
   ```json
   { "id": "<id>", "title": "…", "file": "defis/<id>.rs", "time": 300, "difficulty": 2, "description": "…" }
   ```
   `time` is in seconds.

## Adding a chapter

Add an object to `chapters` with `id`, `emoji`, `title`, `summary`, `lesson` (the path of a Markdown file in `course/<lang>/lessons/`), `exercises` and `quiz`.

Each quiz question looks like this:

```json
{ "q": "The question?", "code": "optional", "choices": ["A", "B", "C"], "answer": 1, "explain": "Why B." }
```

`answer` is the index, from 0, of the right answer.

## Improving error explanations

`course/<lang>/errors.json` maps an error code (`E0382`, `clippy::needless_return`…) to a `title`, an explanation (`explain`) and a way to fix it (`fix`). These texts show up in the terminal, in VS Code and on the site.

The **coach** rules (live advice in VS Code) are in `course/<lang>/lints.json`:

- a regular expression, `pattern`;
- an optional named group, `hl`, to underline only part of the match;
- a `message`;
- an optional replacement, `fix`.

## Translating

All the text lives in `course/<lang>/`. French (`fr`) is the reference; English (`en`) is complete. To add a language:

1. Copy `course/en/` (or `course/fr/`) to `course/<lang>/` and translate `ui.json`, `errors.json`, `lints.json`, `course.json`, the lessons and the challenge statements (`defis/`).
2. Keep the same `id`s, the same file paths and the same quiz answers.
3. **Commented exercises**: `course/<lang>/exercises/…` and `course/<lang>/projets/…` are copies of the exercises where **only the `//` comments** are translated. Code, names and strings stay identical (tests often check French messages).
4. Run `ROUILLE_LANG=<lang> cargo rouille selftest`. For every language other than `fr`, it checks:
   - every key of `ui.json`;
   - the same chapters, exercises, quizzes and challenges as in French, and that the lessons exist;
   - that the code of the translated challenges and exercises is exactly the original's, comments and blank lines aside.

To switch language: `cargo rouille lang <lang>` (or the `ROUILLE_LANG` environment variable). Exercises that are still untouched are replaced by their version in the new language; a modified file, even by a single comment, is never touched. `cargo rouille reset <id>` restores the version in the chosen language. On the site, the language is picked from the header or the footer, and listed in `LANGS` in `site/app.js`.

## Working on the tools

| Tool | Where | How to test |
|---|---|---|
| CLI | `rouille/` (Rust, std only: please don't add dependencies) | `cargo test -p rouille` |
| Site | `site/` (JavaScript, no framework or build step) | `cargo rouille site` |
| Extension | `vscode-extension/` (JavaScript, no dependencies) | `node vscode-extension/test/harness.js` (automated tests), then F5 in VS Code ("Extension Rouille Academy") |

To build the `.vsix` without installing it: `cargo rouille vscode --no-install`.

## Style

- `cargo fmt -p rouille` for Rust (not a plain `cargo fmt`: it would also reformat the exercises, which are broken on purpose).
- Kind messages: we're talking to beginners, informally.
- Short exercises, with only one new idea at a time.
