// 🦀 structs3 — Tuple structs and update syntax
//
// - A "tuple struct" has unnamed fields: `struct Meters(f64);`
//   It gives meaning to a type: you can't mix up
//   metres and seconds anymore!
// - The `..other` syntax copies the remaining fields from another instance.
//
// 1. Define `struct Meters(f64);` and `struct Seconds(f64);`
//    (add `#[derive(Debug, PartialEq, Clone, Copy)]` above each one).
// 2. Complete `speed` (in metres per second).
// 3. In `pro_version`, create a new `Profile` identical to `base` but
//    with `pro: true`, using `..base`.

#[derive(Debug, Clone, PartialEq)]
struct Profile {
    username: String,
    language: String,
    pro: bool,
}

// TODO: Meters and Seconds

fn speed(d: Meters, t: Seconds) -> f64 {
    todo!()
}

fn pro_version(base: Profile) -> Profile {
    todo!()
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
