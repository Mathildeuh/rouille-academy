// 🦀 variables3 — Shadowing (solution)

fn double(text: &str) -> i32 {
    let n = text;
    let n: i32 = n.parse().expect("not a number");
    n * 2
}

fn main() {
    println!("{}", double("21"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_a_text() {
        assert_eq!(double("21"), 42);
        assert_eq!(double("-5"), -10);
    }
}
