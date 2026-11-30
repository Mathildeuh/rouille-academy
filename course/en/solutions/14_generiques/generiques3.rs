// 🦀 generiques3 — Generic traits and where (solution)

fn summarize<T>(elements: &[T]) -> String
where
    T: std::fmt::Display,
{
    let parts: Vec<String> = elements.iter().map(|e| e.to_string()).collect();
    format!("[{}]", parts.join(", "))
}

fn main() {
    println!("{}", summarize(&["a", "b"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summaries() {
        assert_eq!(summarize(&[1, 2, 3]), "[1, 2, 3]");
        assert_eq!(summarize(&["rust"]), "[rust]");
        assert_eq!(summarize::<f64>(&[]), "[]");
    }
}
