// 🦀 if1 — if is an expression (solution)

fn size(n: u32) -> &'static str {
    if n < 10 {
        "small"
    } else if n < 100 {
        "medium"
    } else {
        "big"
    }
}

fn main() {
    println!("{}", size(42));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(size(3), "small");
        assert_eq!(size(42), "medium");
        assert_eq!(size(100), "big");
        assert_eq!(size(9), "small");
    }
}
