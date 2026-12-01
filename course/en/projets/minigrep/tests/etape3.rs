use minigrep::{run, Config};

const TEXT: &str = "fn main() {\n    let x = 5;\n    // TODO: rename x\n    println!(\"{x}\");\n}";

fn config(args: &[&str]) -> Config {
    Config::from_args(args).unwrap()
}

#[test]
fn matching_lines() {
    assert_eq!(run(&config(&["x"]), TEXT), "    let x = 5;\n    // TODO: rename x\n    println!(\"{x}\");");
    assert_eq!(run(&config(&["python"]), TEXT), "");
}

#[test]
fn with_line_numbers() {
    assert_eq!(run(&config(&["-n", "todo", "-i"]), TEXT), "3:    // TODO: rename x");
}

#[test]
fn invert_and_count() {
    assert_eq!(run(&config(&["-v", "x"]), TEXT), "fn main() {\n}");
    assert_eq!(run(&config(&["-c", "x"]), TEXT), "3");
    assert_eq!(run(&config(&["-vc", "x"]), TEXT), "2");
    assert_eq!(run(&config(&["-c", "python"]), TEXT), "0");
}
