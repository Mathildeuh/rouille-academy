fn caesar(text: &str, shift: u8) -> String {
    text
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() {
                ((c as u8 - b'a' + shift % 26) % 26 + b'a') as char
            } else if c.is_ascii_uppercase() {
                ((c as u8 - b'A' + shift % 26) % 26 + b'A') as char
            } else {
                c
            }
        })
        .collect()
}

fn main() {
    println!("{}", caesar("Hello, Ferris!", 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digit() {
        assert_eq!(caesar("abc", 1), "bcd");
        assert_eq!(caesar("xyz", 3), "abc");
        assert_eq!(caesar("Hello, Ferris!", 3), "Khoor, Ihuulv!");
    }

    #[test]
    fn round_trip() {
        assert_eq!(caesar(&caesar("Rust 2024", 7), 19), "Rust 2024");
    }
}
