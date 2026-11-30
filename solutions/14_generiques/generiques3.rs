// 🦀 generiques3 — Traits génériques et where (solution)

fn resumer<T>(elements: &[T]) -> String
where
    T: std::fmt::Display,
{
    let parts: Vec<String> = elements.iter().map(|e| e.to_string()).collect();
    format!("[{}]", parts.join(", "))
}

fn main() {
    println!("{}", resumer(&["a", "b"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resumes() {
        assert_eq!(resumer(&[1, 2, 3]), "[1, 2, 3]");
        assert_eq!(resumer(&["rust"]), "[rust]");
        assert_eq!(resumer::<f64>(&[]), "[]");
    }
}
