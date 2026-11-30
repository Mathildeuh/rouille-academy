// 🦀 structs3 — Tuple structs and update syntax (solution)

#[derive(Debug, Clone, PartialEq)]
struct Profile {
    username: String,
    language: String,
    pro: bool,
}

#[derive(Debug, PartialEq, Clone, Copy)]
struct Meters(f64);

#[derive(Debug, PartialEq, Clone, Copy)]
struct Seconds(f64);

fn speed(d: Meters, t: Seconds) -> f64 {
    d.0 / t.0
}

fn pro_version(base: Profile) -> Profile {
    Profile { pro: true, ..base }
}

fn main() {
    println!("{}", speed(Meters(100.0), Seconds(9.58)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_speed() {
        assert_eq!(speed(Meters(100.0), Seconds(10.0)), 10.0);
    }

    #[test]
    fn goes_pro() {
        let base = Profile { username: "ferris".into(), language: "en".into(), pro: false };
        let p = pro_version(base.clone());
        assert_eq!(p, Profile { pro: true, ..base });
    }
}
