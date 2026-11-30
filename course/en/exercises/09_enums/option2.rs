// 🦀 option2 — Using an Option
//
// To read an Option, several tools:
//   - `match opt { Some(x) => ..., None => ... }`
//   - `if let Some(x) = opt { ... }`
//   - `opt.unwrap_or(default)`, `opt.map(|x| ...)`
//
// `display_name` returns the username if there is one, otherwise "anonymous".
// `username_length` returns the length of the username, or 0.
// Don't use unwrap()!

fn display_name(username: Option<&str>) -> String {
    username.to_string()
}

fn username_length(username: Option<&str>) -> usize {
    username.len()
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
