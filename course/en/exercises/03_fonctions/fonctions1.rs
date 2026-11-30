// 🦀 fonctions1 — Parameters
//
// In Rust, the type of each parameter must be written: `fn f(x: i32)`.
// The compiler doesn't infer parameter types (on purpose:
// a function's signature is a clear contract).

fn square(n) -> i32 {
    n * n
}

fn main() {
    println!("{}", square(7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares() {
        assert_eq!(square(7), 49);
        assert_eq!(square(-3), 9);
    }
}
