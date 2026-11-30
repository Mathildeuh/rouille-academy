// 🦀 variables3 — Shadowing
//
// We get a number as text and we want to double it.
// Tip: you can declare a variable with the same name again with `let`,
// possibly with another type. That's "shadowing".
//
// Turn `n` (a &str) into a number with `.parse()` before multiplying it.

fn double(text: &str) -> i32 {
    let n = text;
    // TODO: declare `n` again here so it becomes an i32.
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
