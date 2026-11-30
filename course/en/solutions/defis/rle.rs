fn compress(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        let mut n = 1;
        while chars.peek() == Some(&c) {
            chars.next();
            n += 1;
        }
        out.push_str(&format!("{n}{c}"));
    }
    out
}

fn main() {
    println!("{}", compress("aaabccdddd"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compresses() {
        assert_eq!(compress("aaabccdddd"), "3a1b2c4d");
        assert_eq!(compress("abc"), "1a1b1c");
        assert_eq!(compress(""), "");
        assert_eq!(compress("🦀🦀"), "2🦀");
        assert_eq!(compress("aaaaaaaaaaaab"), "12a1b");
    }
}
