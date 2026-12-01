//! Chargement du cours (course/<langue>/course.json) et des textes d'interface.

use crate::json::Json;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// Un fichier `exercises/xx/nom.rs` = un binaire du package `exercises`.
    File,
    /// Une étape d'un mini-projet : crate `projets/<package>` + tests d'intégration.
    Step,
}

#[derive(Clone, Debug)]
pub struct Exercise {
    pub id: String,
    pub chapter: String,
    pub kind: Kind,
    pub title: String,
    pub file: String,
    pub difficulty: u32,
    pub hint: String,
    pub package: String,
    pub tests: Vec<String>,
    /// 2 pour la Saison 2 (projets ouverts après la fin) : hors de la fin du parcours et des badges.
    pub season: u32,
}

#[derive(Clone, Debug)]
pub struct Chapter {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub emoji: String,
    pub exercises: Vec<String>,
    pub quiz_len: usize,
    pub season: u32,
}

#[derive(Clone, Debug)]
pub struct Defi {
    pub id: String,
    pub title: String,
    pub file: String,
    pub time: u64,
    pub difficulty: u32,
    pub description: String,
}

pub struct Course {
    pub root: PathBuf,
    pub lang: String,
    pub dir: PathBuf,
    pub raw: Json,
    pub chapters: Vec<Chapter>,
    pub exercises: Vec<Exercise>,
    pub defis: Vec<Defi>,
    pub errors: Json,
    pub ui: Json,
}

fn is_root(p: &Path) -> bool {
    p.join("course").is_dir() && p.join("rouille").join("Cargo.toml").is_file()
}

pub fn find_root() -> Option<PathBuf> {
    if let Ok(cwd) = std::env::current_dir() {
        for a in cwd.ancestors() {
            if is_root(a) {
                return Some(a.to_path_buf());
            }
        }
    }
    let fallback = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()?
        .to_path_buf();
    is_root(&fallback).then_some(fallback)
}

fn read_json(p: &Path) -> Result<Json, String> {
    let txt = std::fs::read_to_string(p)
        .map_err(|e| format!("Impossible de lire {}: {e}", p.display()))?;
    Json::parse(&txt).map_err(|e| format!("{}: {e}", p.display()))
}

impl Course {
    pub fn load() -> Result<Course, String> {
        let root = find_root()
            .ok_or("Dossier Rouille Academy introuvable (lance la commande depuis le repo).")?;
        let wanted = std::env::var("ROUILLE_LANG")
            .ok()
            .or_else(|| std::fs::read_to_string(root.join(".rouille").join("lang")).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "fr".to_string());
        let lang = if root
            .join("course")
            .join(&wanted)
            .join("course.json")
            .is_file()
        {
            wanted
        } else {
            "fr".to_string()
        };
        let dir = root.join("course").join(&lang);
        let raw = read_json(&dir.join("course.json"))?;
        let errors = read_json(&dir.join("errors.json")).unwrap_or_else(|_| Json::obj());
        let ui = read_json(&dir.join("ui.json")).unwrap_or_else(|_| Json::obj());

        let mut chapters = vec![];
        let mut exercises = vec![];
        for ch in raw["chapters"].arr() {
            let cid = ch["id"].str_or("").to_string();
            let season = ch["season"].u64_or(1) as u32;
            let mut ids = vec![];
            for e in ch["exercises"].arr() {
                let kind = if e["kind"].str() == Some("step") {
                    Kind::Step
                } else {
                    Kind::File
                };
                let ex = Exercise {
                    id: e["id"].str_or("").to_string(),
                    chapter: cid.clone(),
                    kind,
                    title: e["title"].str_or(e["id"].str_or("")).to_string(),
                    file: e["file"].str_or("").to_string(),
                    difficulty: e["difficulty"].u64_or(1) as u32,
                    hint: e["hint"].str_or("").to_string(),
                    package: e["package"].str_or("exercises").to_string(),
                    tests: e["tests"]
                        .arr()
                        .iter()
                        .filter_map(|t| t.str().map(String::from))
                        .collect(),
                    season,
                };
                ids.push(ex.id.clone());
                exercises.push(ex);
            }
            chapters.push(Chapter {
                id: cid,
                kind: ch["kind"].str_or("lesson").to_string(),
                title: ch["title"].str_or("").to_string(),
                emoji: ch["emoji"].str_or("🦀").to_string(),
                exercises: ids,
                quiz_len: ch["quiz"].arr().len(),
                season,
            });
        }
        let defis = raw["defis"]
            .arr()
            .iter()
            .map(|d| Defi {
                id: d["id"].str_or("").to_string(),
                title: d["title"].str_or("").to_string(),
                file: d["file"].str_or("").to_string(),
                time: d["time"].u64_or(300),
                difficulty: d["difficulty"].u64_or(1) as u32,
                description: d["description"].str_or("").to_string(),
            })
            .collect();
        Ok(Course {
            root,
            lang,
            dir,
            raw,
            chapters,
            exercises,
            defis,
            errors,
            ui,
        })
    }

    pub fn ex(&self, id: &str) -> Option<&Exercise> {
        self.exercises.iter().find(|e| e.id == id)
    }

    pub fn chapter(&self, id: &str) -> Option<&Chapter> {
        self.chapters.iter().find(|c| c.id == id)
    }

    pub fn defi(&self, id: &str) -> Option<&Defi> {
        self.defis.iter().find(|d| d.id == id)
    }

    pub fn abs(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    /// La solution d'un exercice, dans la langue du cours quand elle est traduite
    /// (`course/<langue>/solutions/…`, où les noms et les textes du code sont traduits).
    pub fn solution_rel(&self, ex: &Exercise) -> String {
        let rel = format!("solutions/{}", ex.file.trim_start_matches("exercises/"));
        let tr = format!("course/{}/{rel}", self.lang);
        if self.lang != "fr" && self.abs(&tr).is_file() {
            tr
        } else {
            rel
        }
    }

    /// Les fichiers de tests d'un mini-projet (vide pour un exercice simple).
    pub fn project_tests(&self, package: &str) -> Vec<String> {
        let mut v: Vec<String> = self
            .exercises
            .iter()
            .filter(|e| e.kind == Kind::Step && e.package == package)
            .flat_map(|e| {
                e.tests
                    .iter()
                    .map(|t| format!("projets/{package}/tests/{t}.rs"))
            })
            .collect();
        v.dedup();
        v
    }

    /// Texte d'interface traduit (clé absente => la clé elle-même).
    pub fn t(&self, key: &str) -> String {
        self.ui[key]
            .str()
            .map(String::from)
            .unwrap_or_else(|| key.to_string())
    }

    /// Texte d'interface avec paramètres `{nom}`.
    pub fn tf(&self, key: &str, args: &[(&str, String)]) -> String {
        let mut s = self.t(key);
        for (k, v) in args {
            s = s.replace(&format!("{{{k}}}"), v);
        }
        s
    }
}
