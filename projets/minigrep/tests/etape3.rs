use minigrep::{executer, Config};

const TEXTE: &str = "fn main() {\n    let x = 5;\n    // TODO : nommer x\n    println!(\"{x}\");\n}";

fn config(args: &[&str]) -> Config {
    Config::depuis_args(args).unwrap()
}

#[test]
fn les_lignes_trouvees() {
    assert_eq!(executer(&config(&["x"]), TEXTE), "    let x = 5;\n    // TODO : nommer x\n    println!(\"{x}\");");
    assert_eq!(executer(&config(&["python"]), TEXTE), "");
}

#[test]
fn avec_les_numeros() {
    assert_eq!(executer(&config(&["-n", "todo", "-i"]), TEXTE), "3:    // TODO : nommer x");
}

#[test]
fn inverse_et_compte() {
    assert_eq!(executer(&config(&["-v", "x"]), TEXTE), "fn main() {\n}");
    assert_eq!(executer(&config(&["-c", "x"]), TEXTE), "3");
    assert_eq!(executer(&config(&["-vc", "x"]), TEXTE), "2");
    assert_eq!(executer(&config(&["-c", "python"]), TEXTE), "0");
}
