// 🦀 variables1 — Declaring a variable
//
// The compiler doesn't know `x`: it was never declared.
// In Rust, you create a variable with the `let` keyword.
//
// ✅ Solved when the code compiles and the tests pass.
//    VS Code: save (Ctrl+S). Terminal: `cargo rouille watch`.

fn the_answer() -> i32 {
    x = 40;
    x + 2
}

fn main() {
    println!("The answer is {}", the_answer());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_42() {
        assert_eq!(the_answer(), 42);
    }
}
