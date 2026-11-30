// 🦀 emprunt2 — Mutable borrow &mut (solution)

fn shout(s: &mut String) {
    s.push_str(" !!!");
}

fn message() -> String {
    let mut text = String::from("Rust");
    shout(&mut text);
    text
}

fn main() {
    println!("{}", message());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shouts() {
        assert_eq!(message(), "Rust !!!");
    }
}
