//! 🔎 Open project: mini-grep
//!
//! A small `grep`, the tool that searches a text for a pattern, in 3 steps:
//!
//!   1. search: the lines that contain the pattern, with their number (lifetimes)
//!   2. the options: read arguments like `-i -n pattern` (error enum, Result)
//!   3. the result: what the command prints, depending on the options
//!
//! No files here: the whole text is given. The real program, which reads
//! the command-line arguments and a file, is the lesson's bonus.

/// A matching line: its number (from 1) and its text, borrowed from the original text.
pub type Line<'a> = (usize, &'a str);

// ---------------------------------------------------------------- step 1

/// The lines of `text` that contain `pattern`, numbered from 1.
/// The returned lines BORROW the text: no copy.
pub fn search<'a>(pattern: &str, text: &'a str) -> Vec<Line<'a>> {
    todo!("step 1")
}

/// The same, ignoring case: "Rust" finds "rust" and "RUST".
/// The returned line keeps its original case.
pub fn search_case_insensitive<'a>(pattern: &str, text: &'a str) -> Vec<Line<'a>> {
    todo!("step 1")
}

// ---------------------------------------------------------------- step 2

#[derive(Debug, PartialEq, Default)]
pub struct Config {
    pub pattern: String,
    /// -i: ignore case
    pub ignore_case: bool,
    /// -v: the lines that do NOT contain the pattern
    pub invert: bool,
    /// -c: only the number of lines
    pub count: bool,
    /// -n: each line preceded by its number
    pub line_numbers: bool,
}

#[derive(Debug, PartialEq)]
pub enum ConfigError {
    /// No pattern in the arguments.
    MissingPattern,
    /// An option that does not exist, for example `UnknownOption("-x".into())`.
    UnknownOption(String),
    /// More than one argument that is not an option.
    TooManyArguments,
}

impl Config {
    /// Reads arguments like `["-i", "-n", "rust"]`. Options can be grouped:
    /// `-in` means `-i -n`. The first argument that does not start with `-` is the pattern.
    pub fn from_args(args: &[&str]) -> Result<Config, ConfigError> {
        todo!("step 2")
    }
}

// ---------------------------------------------------------------- step 3

/// What the command prints: the kept lines, one per line (separated by "\n",
/// no "\n" at the end), preceded by "number:" with -n. With -c, only how many there are.
pub fn run(config: &Config, text: &str) -> String {
    todo!("step 3")
}
