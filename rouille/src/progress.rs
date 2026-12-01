//! Progression du joueur (.rouille/progress.json) : XP, niveaux, badges, séries.

use crate::course::Course;
use crate::json::Json;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub const LEVELS: [u64; 10] = [0, 40, 100, 180, 280, 400, 550, 720, 900, 1100];

pub struct Progress {
    pub data: Json,
    path: PathBuf,
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Date du jour (UTC) au format AAAA-MM-JJ, sans dépendance.
pub fn date_from_days(days: i64) -> String {
    // Algorithme de Howard Hinnant (civil_from_days).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn today_days() -> i64 {
    (now_secs() / 86_400) as i64
}

impl Progress {
    pub fn load(c: &Course) -> Progress {
        let path = c.root.join(".rouille").join("progress.json");
        let data = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| Json::parse(&s).ok())
            .unwrap_or_else(Json::obj);
        Progress { data, path }
    }

    pub fn save(&self) {
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = self.path.with_extension("json.tmp");
        if std::fs::write(&tmp, self.data.pretty()).is_ok() {
            let _ = std::fs::rename(&tmp, &self.path);
        }
    }

    pub fn is_done(&self, id: &str) -> bool {
        !self.data["done"][id].is_null()
    }

    fn in_list(&self, list: &str, id: &str) -> bool {
        self.data[list].arr().iter().any(|v| v.str() == Some(id))
    }

    fn add_to_list(&mut self, list: &str, id: &str) {
        if !self.in_list(list, id) {
            let mut arr = self.data[list].clone();
            arr.push(id);
            self.data.set(list, arr);
        }
    }

    pub fn hint_used(&self, id: &str) -> bool {
        self.in_list("hints", id)
    }
    pub fn solution_seen(&self, id: &str) -> bool {
        self.in_list("solutions", id)
    }
    pub fn mark_hint(&mut self, id: &str) {
        self.add_to_list("hints", id)
    }
    pub fn mark_solution(&mut self, id: &str) {
        self.add_to_list("solutions", id)
    }

    pub fn mark_done(&mut self, id: &str, xp: u64) {
        let rec = Json::obj()
            .with("xp", xp)
            .with("date", date_from_days(today_days()));
        self.data.entry_obj("done").set(id, rec);
    }

    pub fn add_day(&mut self) {
        let d = date_from_days(today_days());
        self.add_to_list("days", &d);
    }

    /// Enregistre un score de quiz. Retourne l'XP gagnée (5 XP par bonne réponse au-delà du record).
    pub fn record_quiz(&mut self, chapter: &str, score: u64, total: u64) -> u64 {
        let best = self.data["quiz"][chapter]["best"].u64_or(0);
        let score = score.min(total);
        let gained = score.saturating_sub(best) * 5;
        if score >= best {
            let rec = Json::obj()
                .with("best", score)
                .with("total", total)
                .with("xp", score.max(best) * 5);
            self.data.entry_obj("quiz").set(chapter, rec);
        }
        if gained > 0 {
            self.add_day();
        }
        gained
    }

    pub fn total_xp(&self) -> u64 {
        let sum = |key: &str| -> u64 {
            let o = &self.data[key];
            o.keys().iter().map(|k| o[k.as_str()]["xp"].u64_or(0)).sum()
        };
        sum("done") + sum("quiz") + sum("defis")
    }

    pub fn streak(&self) -> u64 {
        let days: Vec<String> = self.data["days"]
            .arr()
            .iter()
            .filter_map(|d| d.str().map(String::from))
            .collect();
        let today = today_days();
        let has = |off: i64| days.contains(&date_from_days(today - off));
        let start = if has(0) {
            0
        } else if has(1) {
            1
        } else {
            return 0;
        };
        let mut n = 0;
        while has(start + n) {
            n += 1;
        }
        n as u64
    }
}

/// XP accordée pour un exercice réussi.
pub fn xp_for(difficulty: u32, p: &Progress, id: &str) -> u64 {
    let base = difficulty as u64 * 10;
    if p.solution_seen(id) {
        2
    } else if p.hint_used(id) {
        base * 3 / 4
    } else {
        base
    }
}

pub fn level_of(xp: u64) -> usize {
    LEVELS.iter().rposition(|&t| xp >= t).unwrap_or(0)
}

pub fn next_exercise(c: &Course, p: &Progress) -> Option<String> {
    c.exercises
        .iter()
        .find(|e| !p.is_done(&e.id))
        .map(|e| e.id.clone())
}

fn chapter_done(c: &Course, p: &Progress, id: &str) -> bool {
    c.chapter(id)
        .is_some_and(|ch| !ch.exercises.is_empty() && ch.exercises.iter().all(|e| p.is_done(e)))
}

/// Liste des badges : (id, débloqué).
pub fn badges(c: &Course, p: &Progress) -> Vec<(&'static str, bool)> {
    // la Saison 2 ne compte pas dans les badges du parcours
    let course: Vec<_> = c.exercises.iter().filter(|e| e.season < 2).collect();
    let done = course.iter().filter(|e| p.is_done(&e.id)).count();
    let clean = c
        .exercises
        .iter()
        .filter(|e| p.is_done(&e.id) && !p.hint_used(&e.id) && !p.solution_seen(&e.id))
        .count();
    let quiz = &p.data["quiz"];
    let quiz_perfect = |ch: &str| {
        let q = &quiz[ch];
        !q.is_null() && q["best"].u64_or(0) >= q["total"].u64_or(1)
    };
    let quiz_chapters: Vec<_> = c.chapters.iter().filter(|ch| ch.quiz_len > 0).collect();
    let projects: Vec<_> = c
        .chapters
        .iter()
        .filter(|ch| ch.kind == "project" && ch.season < 2)
        .collect();
    let defis = &p.data["defis"];
    let defi_fast = c.defis.iter().any(|d| {
        let b = defis[d.id.as_str()]["best"].u64_or(u64::MAX);
        b <= d.time / 2
    });
    let streak = p.streak();
    vec![
        ("first_step", done >= 1),
        ("five", done >= 5),
        ("twenty", done >= 20),
        ("clean10", clean >= 10),
        (
            "owner",
            chapter_done(c, p, "ownership") && chapter_done(c, p, "emprunts"),
        ),
        (
            "traits",
            chapter_done(c, p, "traits") && chapter_done(c, p, "generiques"),
        ),
        ("lifetimes", chapter_done(c, p, "lifetimes")),
        ("fearless", chapter_done(c, p, "concurrence")),
        (
            "builder",
            projects.iter().any(|ch| chapter_done(c, p, &ch.id)),
        ),
        (
            "architect",
            !projects.is_empty() && projects.iter().all(|ch| chapter_done(c, p, &ch.id)),
        ),
        ("quiz1", quiz_chapters.iter().any(|ch| quiz_perfect(&ch.id))),
        (
            "quiz_all",
            !quiz_chapters.is_empty() && quiz_chapters.iter().all(|ch| quiz_perfect(&ch.id)),
        ),
        ("defi1", !defis.keys().is_empty()),
        ("speed", defi_fast),
        ("streak3", streak >= 3),
        ("streak7", streak >= 7),
        ("complete", done == course.len() && done > 0),
    ]
}

pub fn stats(c: &Course, p: &Progress) -> Json {
    let xp = p.total_xp();
    let lvl = level_of(xp);
    let course = c.exercises.iter().filter(|e| e.season < 2);
    let total = course.clone().count();
    let done = course.filter(|e| p.is_done(&e.id)).count();
    let mut chapters = Json::obj();
    for ch in &c.chapters {
        let d = ch.exercises.iter().filter(|e| p.is_done(e)).count();
        chapters.set(
            &ch.id,
            Json::obj()
                .with("done", d)
                .with("total", ch.exercises.len()),
        );
    }
    let badges: Vec<Json> = badges(c, p)
        .into_iter()
        .map(|(id, ok)| {
            Json::obj()
                .with("id", id)
                .with("unlocked", ok)
                .with("name", c.t(&format!("badge.{id}.name")))
                .with("desc", c.t(&format!("badge.{id}.desc")))
        })
        .collect();
    Json::obj()
        .with("xp", xp)
        .with("level", lvl)
        .with("level_title", c.t(&format!("level.{lvl}")))
        .with("level_xp", LEVELS[lvl])
        .with("next_xp", LEVELS.get(lvl + 1).copied())
        .with("done", done)
        .with("total", total)
        .with("streak", p.streak())
        .with("next", next_exercise(c, p))
        .with("chapters", chapters)
        .with("badges", badges)
        .with("progress", p.data.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates() {
        assert_eq!(date_from_days(0), "1970-01-01");
        assert_eq!(date_from_days(20_422), "2025-11-30");
        assert_eq!(date_from_days(11_016), "2000-02-29");
    }
    #[test]
    fn niveaux() {
        assert_eq!(level_of(0), 0);
        assert_eq!(level_of(39), 0);
        assert_eq!(level_of(40), 1);
        assert_eq!(level_of(99_999), LEVELS.len() - 1);
    }
}
