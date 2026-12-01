# 🔎 Season 2: mini-grep

The course is over, time for open projects. The first one: a small `grep`, the tool that searches a text for a pattern. It is the project from chapter 12 of the Rust Book, done your way, step by step.

Code: `projets/minigrep/src/lib.rs`, tests: `projets/minigrep/tests/`.

## Step 1: search

`search(pattern, text)` returns the lines that contain the pattern, with their number (from 1). The returned lines **borrow** the text: the lifetime `'a` tells the compiler that the result lives as long as `text`, not `pattern`.

```rust
text.lines().enumerate()   // (0, "first line"), (1, …)
```

For `search_case_insensitive`, compare lowercase versions (`to_lowercase()`), but return the original line.

## Step 2: the options

`Config::from_args(&["-i", "-n", "rust"])` reads the arguments as a real program would. Options can be grouped (`-in`), an unknown option is an error, and there must be one pattern, exactly one.

An `enum` for the errors, and `?` or `ok_or` to pass them up:

```rust
config.pattern = pattern.ok_or(ConfigError::MissingPattern)?;
```

## Step 3: the result

`run(&config, text)` produces what the command prints: the kept lines (`-v` inverts the choice), preceded by their number with `-n`, or only how many there are with `-c`.

> 🏁 Bonus: the real program. In `src/main.rs`, read `std::env::args()`, open the file with `std::fs::read_to_string`, print `run(...)` and, on error, a message with `eprintln!` and a non-zero exit code.
