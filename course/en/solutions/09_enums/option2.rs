// 🦀 option2 — Using an Option (solution)

fn display_name(username: Option<&str>) -> String {
    username.unwrap_or("anonymous").to_string()
}

fn username_length(username: Option<&str>) -> usize {
    username.map(|p| p.len()).unwrap_or(0)
}

fn main() {
    println!("{}", display_name(None));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(display_name(Some("ferris")), "ferris");
        assert_eq!(display_name(None), "anonymous");
    }

    #[test]
    fn lengths() {
        assert_eq!(username_length(Some("abc")), 3);
        assert_eq!(username_length(None), 0);
    }
}
