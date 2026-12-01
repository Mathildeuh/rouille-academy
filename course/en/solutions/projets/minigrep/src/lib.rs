//! 🔎 Open project: mini-grep (solution)

/// A matching line: its number (from 1) and its text, borrowed from the original text.
pub type Line<'a> = (usize, &'a str);

// ---------------------------------------------------------------- step 1

pub fn search<'a>(pattern: &str, text: &'a str) -> Vec<Line<'a>> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| l.contains(pattern))
        .map(|(i, l)| (i + 1, l))
        .collect()
}

pub fn search_case_insensitive<'a>(pattern: &str, text: &'a str) -> Vec<Line<'a>> {
    let pattern = pattern.to_lowercase();
    text.lines()
        .enumerate()
        .filter(|(_, l)| l.to_lowercase().contains(&pattern))
        .map(|(i, l)| (i + 1, l))
        .collect()
}

// ---------------------------------------------------------------- step 2

#[derive(Debug, PartialEq, Default)]
pub struct Config {
    pub pattern: String,
    pub ignore_case: bool,
    pub invert: bool,
    pub count: bool,
    pub line_numbers: bool,
}

#[derive(Debug, PartialEq)]
pub enum ConfigError {
    MissingPattern,
    UnknownOption(String),
    TooManyArguments,
}

impl Config {
    pub fn from_args(args: &[&str]) -> Result<Config, ConfigError> {
        let mut config = Config::default();
        let mut pattern = None;
        for arg in args {
            if let Some(letters) = arg.strip_prefix('-').filter(|l| !l.is_empty()) {
                for c in letters.chars() {
                    match c {
                        'i' => config.ignore_case = true,
                        'v' => config.invert = true,
                        'c' => config.count = true,
                        'n' => config.line_numbers = true,
                        other => return Err(ConfigError::UnknownOption(format!("-{other}"))),
                    }
                }
            } else if pattern.is_none() {
                pattern = Some(arg.to_string());
            } else {
                return Err(ConfigError::TooManyArguments);
            }
        }
        config.pattern = pattern.ok_or(ConfigError::MissingPattern)?;
        Ok(config)
    }
}

// ---------------------------------------------------------------- step 3

pub fn run(config: &Config, text: &str) -> String {
    let pattern = if config.ignore_case { config.pattern.to_lowercase() } else { config.pattern.to_string() };
    let lines: Vec<Line> = text
        .lines()
        .enumerate()
        .filter(|(_, l)| {
            let found = if config.ignore_case { l.to_lowercase().contains(&pattern) } else { l.contains(&pattern) };
            found != config.invert
        })
        .map(|(i, l)| (i + 1, l))
        .collect();
    if config.count {
        lines.len().to_string()
    } else {
        lines
            .iter()
            .map(|(n, l)| if config.line_numbers { format!("{n}:{l}") } else { l.to_string() })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
