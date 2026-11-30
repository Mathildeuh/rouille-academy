// Bug of the day: On another thread
//
// `len_elsewhere` computes the length of the name on another thread.
// This code does not compile. Fix it without touching the tests.

use std::thread;

fn len_elsewhere(name: String) -> usize {
    let handle = thread::spawn(|| name.len());
    handle.join().unwrap()
}

fn main() {
    println!("{}", len_elsewhere(String::from("ferris")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(len_elsewhere(String::from("ferris")), 6);
    }
}
