// 🦀 emprunt2 — Mutable borrow &mut
//
// A `&` reference only lets you READ. To MODIFY a borrowed
// value, you need a mutable reference `&mut`… and the original
// variable must itself be `mut`.
//
// Three small fixes are needed here.

fn shout(s: &String) {
    s.push_str(" !!!");
}

fn message() -> String {
    let text = String::from("Rust");
    shout(&text);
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
