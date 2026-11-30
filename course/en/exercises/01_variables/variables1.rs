// 🦀 variables1 — Declaring a variable
//
// The compiler doesn't know `x`: it was never declared.
// In Rust, you create a variable with the `let` keyword.
//
// ✅ Solved when the code compiles and the tests pass.
//    VS Code: save (Ctrl+S). Terminal: `cargo rouille watch`.

fn la_reponse() -> i32 {
    x = 40;
    x + 2
}

fn main() {
    println!("La réponse est {}", la_reponse());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renvoie_42() {
        assert_eq!(la_reponse(), 42);
    }
}
