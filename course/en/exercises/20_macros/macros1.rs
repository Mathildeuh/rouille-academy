// 🦀 macros1 — macro_rules! and fragments
//
// A declarative macro turns code into code, BEFORE compilation:
//     macro_rules! name { ($x:expr) => { ... }; }
// You call it with a `!`: `name!(...)`.
//
// Each captured argument has a "fragment" that says what it can be:
//   - `expr`  : an expression (4, 2 + 1, f(x)…)
//   - `ident` : an identifier (a variable or function name)
//   - `ty`    : a type, `tt`: any token…
//
// The `carre!` (square) macro captures an `ident`… but it's called with numbers!
// Pick the right fragment.

macro_rules! carre {
    ($x:ident) => {
        $x * $x
    };
}

fn main() {
    println!("{}", carre!(2 + 1));
}

#[cfg(test)]
mod tests {
    #[test]
    fn carres() {
        assert_eq!(carre!(4), 16);
        assert_eq!(carre!(2 + 1), 9);
        assert_eq!(carre!(1.5), 2.25);
    }
}
