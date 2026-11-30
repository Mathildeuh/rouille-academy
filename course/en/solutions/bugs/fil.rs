// Bug of the day: On another thread (solution)

use std::thread;

fn len_elsewhere(name: String) -> usize {
    let handle = thread::spawn(move || name.len());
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
