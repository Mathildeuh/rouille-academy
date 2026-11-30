// 🦀 closures1 — Closures
//
// A closure is an anonymous function that can CAPTURE variables
// from its environment: `let ajoute = |x| x + n;`
//
// `make_adder(n)` returns a closure that adds n to its argument.
// Problem: the closure borrows `n`, which disappears at the end of the function.
// A keyword lets the closure take ownership of what it captures…

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    |x| x + n
}

fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn main() {
    let plus5 = make_adder(5);
    println!("{}", plus5(10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_two() {
        let plus5 = make_adder(5);
        assert_eq!(plus5(10), 15);
        assert_eq!(apply_twice(plus5, 0), 10);
        assert_eq!(apply_twice(|x| x * 3, 2), 18);
    }
}
