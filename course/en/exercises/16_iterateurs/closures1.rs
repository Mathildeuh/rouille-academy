// 🦀 closures1 — Closures
//
// A closure is an anonymous function that can CAPTURE variables
// from its environment: `let ajoute = |x| x + n;`
//
// `fabrique_additionneur(n)` (adder factory) returns a closure that adds n to its argument.
// Problem: the closure borrows `n`, which disappears at the end of the function.
// A keyword lets the closure take ownership of what it captures…

fn fabrique_additionneur(n: i32) -> impl Fn(i32) -> i32 {
    |x| x + n
}

fn appliquer_deux_fois(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn main() {
    let plus5 = fabrique_additionneur(5);
    println!("{}", plus5(10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn additionne() {
        let plus5 = fabrique_additionneur(5);
        assert_eq!(plus5(10), 15);
        assert_eq!(appliquer_deux_fois(plus5, 0), 10);
        assert_eq!(appliquer_deux_fois(|x| x * 3, 2), 18);
    }
}
