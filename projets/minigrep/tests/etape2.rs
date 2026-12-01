use minigrep::{Config, ErreurConfig};

#[test]
fn un_motif_seul() {
    let c = Config::depuis_args(&["crabe"]).unwrap();
    assert_eq!(c, Config { motif: "crabe".into(), ..Config::default() });
}

#[test]
fn des_options_separees_ou_groupees() {
    let c = Config::depuis_args(&["-i", "-n", "rust"]).unwrap();
    assert!(c.sans_casse && c.numeros && !c.inverse && !c.compter);
    assert_eq!(c.motif, "rust");
    let c = Config::depuis_args(&["-vc", "rust"]).unwrap();
    assert!(c.inverse && c.compter && !c.sans_casse && !c.numeros);
    // une option peut venir après le motif
    let c = Config::depuis_args(&["rust", "-i"]).unwrap();
    assert!(c.sans_casse);
}

#[test]
fn les_erreurs() {
    assert_eq!(Config::depuis_args(&[]), Err(ErreurConfig::MotifManquant));
    assert_eq!(Config::depuis_args(&["-i"]), Err(ErreurConfig::MotifManquant));
    assert_eq!(Config::depuis_args(&["-x", "rust"]), Err(ErreurConfig::OptionInconnue("-x".into())));
    assert_eq!(Config::depuis_args(&["-iz", "rust"]), Err(ErreurConfig::OptionInconnue("-z".into())));
    assert_eq!(Config::depuis_args(&["rust", "crabe"]), Err(ErreurConfig::TropDArguments));
}
