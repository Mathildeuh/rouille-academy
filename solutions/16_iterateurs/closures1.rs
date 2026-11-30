// 🦀 closures1 — Les closures (solution)

fn fabrique_additionneur(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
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
