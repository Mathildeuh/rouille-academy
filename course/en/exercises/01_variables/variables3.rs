// 🦀 variables3 — Shadowing
//
// We get a number as text and we want to double it.
// Tip: you can declare a variable with the same name again with `let`,
// possibly with another type. That's "shadowing".
//
// Turn `n` (a &str) into a number with `.parse()` before multiplying it.

fn doubler(texte: &str) -> i32 {
    let n = texte;
    // TODO: declare `n` again here so it becomes an i32.
    n * 2
}

fn main() {
    println!("{}", doubler("21"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_un_texte() {
        assert_eq!(doubler("21"), 42);
        assert_eq!(doubler("-5"), -10);
    }
}
