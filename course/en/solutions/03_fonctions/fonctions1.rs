// 🦀 fonctions1 — Parameters (solution)

fn square(n: i32) -> i32 {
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
