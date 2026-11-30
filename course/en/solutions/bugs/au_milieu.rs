// Bug of the day: In the middle (solution)

fn middle(v: &[char]) -> char {
    let i: i32 = v.len() as i32 / 2;
    v[i as usize]
}

fn main() {
    println!("{}", middle(&['a', 'b', 'c']));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(middle(&['a', 'b', 'c']), 'b');
        assert_eq!(middle(&['r', 'u', 's', 't', '!']), 's');
    }
}
