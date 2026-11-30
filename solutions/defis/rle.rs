fn compresser(s: &str) -> String {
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
    println!("{}", compresser("aaabccdddd"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compresse() {
        assert_eq!(compresser("aaabccdddd"), "3a1b2c4d");
        assert_eq!(compresser("abc"), "1a1b1c");
        assert_eq!(compresser(""), "");
        assert_eq!(compresser("🦀🦀"), "2🦀");
        assert_eq!(compresser("aaaaaaaaaaaab"), "12a1b");
    }
}
