//! 🔎 Projet ouvert : mini-grep (solution)

/// Une ligne trouvée : son numéro (à partir de 1) et son texte, emprunté au texte d'origine.
pub type Ligne<'a> = (usize, &'a str);

// ---------------------------------------------------------------- étape 1

pub fn chercher<'a>(motif: &str, texte: &'a str) -> Vec<Ligne<'a>> {
    texte
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains(motif))
        .map(|(i, l)| (i + 1, l))
        .collect()
}

pub fn chercher_sans_casse<'a>(motif: &str, texte: &'a str) -> Vec<Ligne<'a>> {
    let motif = motif.to_lowercase();
    texte
        .lines()
        .enumerate()
        .filter(|(_, l)| l.to_lowercase().contains(&motif))
        .map(|(i, l)| (i + 1, l))
        .collect()
}

// ---------------------------------------------------------------- étape 2

#[derive(Debug, PartialEq, Default)]
pub struct Config {
    pub motif: String,
    pub sans_casse: bool,
    pub inverse: bool,
    pub compter: bool,
    pub numeros: bool,
}

#[derive(Debug, PartialEq)]
pub enum ErreurConfig {
    MotifManquant,
    OptionInconnue(String),
    TropDArguments,
}

impl Config {
    pub fn depuis_args(args: &[&str]) -> Result<Config, ErreurConfig> {
        let mut config = Config::default();
        let mut motif = None;
        for arg in args {
            if let Some(lettres) = arg.strip_prefix('-').filter(|l| !l.is_empty()) {
                for c in lettres.chars() {
                    match c {
                        'i' => config.sans_casse = true,
                        'v' => config.inverse = true,
                        'c' => config.compter = true,
                        'n' => config.numeros = true,
                        autre => return Err(ErreurConfig::OptionInconnue(format!("-{autre}"))),
                    }
                }
            } else if motif.is_none() {
                motif = Some(arg.to_string());
            } else {
                return Err(ErreurConfig::TropDArguments);
            }
        }
        config.motif = motif.ok_or(ErreurConfig::MotifManquant)?;
        Ok(config)
    }
}

// ---------------------------------------------------------------- étape 3

pub fn executer(config: &Config, texte: &str) -> String {
    let motif = if config.sans_casse { config.motif.to_lowercase() } else { config.motif.to_string() };
    let lignes: Vec<Ligne> = texte
        .lines()
        .enumerate()
        .filter(|(_, l)| {
            let trouve = if config.sans_casse { l.to_lowercase().contains(&motif) } else { l.contains(&motif) };
            trouve != config.inverse
        })
        .map(|(i, l)| (i + 1, l))
        .collect();
    if config.compter {
        lignes.len().to_string()
    } else {
        lignes
            .iter()
            .map(|(n, l)| if config.numeros { format!("{n}:{l}") } else { l.to_string() })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
