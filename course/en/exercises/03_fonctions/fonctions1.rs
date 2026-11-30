// 🦀 fonctions1 — Parameters
//
// In Rust, the type of each parameter must be written: `fn f(x: i32)`.
// The compiler doesn't infer parameter types (on purpose:
// a function's signature is a clear contract).

fn carre(n) -> i32 {
    n * n
}

fn main() {
    println!("{}", carre(7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carres() {
        assert_eq!(carre(7), 49);
        assert_eq!(carre(-3), 9);
    }
}
