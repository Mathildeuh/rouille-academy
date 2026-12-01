use minigrep::{Config, ConfigError};

#[test]
fn a_pattern_alone() {
    let c = Config::from_args(&["crab"]).unwrap();
    assert_eq!(c, Config { pattern: "crab".into(), ..Config::default() });
}

#[test]
fn separate_or_grouped_options() {
    let c = Config::from_args(&["-i", "-n", "rust"]).unwrap();
    assert!(c.ignore_case && c.line_numbers && !c.invert && !c.count);
    assert_eq!(c.pattern, "rust");
    let c = Config::from_args(&["-vc", "rust"]).unwrap();
    assert!(c.invert && c.count && !c.ignore_case && !c.line_numbers);
    // an option can come after the pattern
    let c = Config::from_args(&["rust", "-i"]).unwrap();
    assert!(c.ignore_case);
}

#[test]
fn errors() {
    assert_eq!(Config::from_args(&[]), Err(ConfigError::MissingPattern));
    assert_eq!(Config::from_args(&["-i"]), Err(ConfigError::MissingPattern));
    assert_eq!(Config::from_args(&["-x", "rust"]), Err(ConfigError::UnknownOption("-x".into())));
    assert_eq!(Config::from_args(&["-iz", "rust"]), Err(ConfigError::UnknownOption("-z".into())));
    assert_eq!(Config::from_args(&["rust", "crab"]), Err(ConfigError::TooManyArguments));
}
