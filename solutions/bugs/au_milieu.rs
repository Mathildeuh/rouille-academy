// Bug du jour : Au milieu (solution)

fn au_milieu(v: &[char]) -> char {
    let i: i32 = v.len() as i32 / 2;
    v[i as usize]
}

fn main() {
    println!("{}", au_milieu(&['a', 'b', 'c']));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(au_milieu(&['a', 'b', 'c']), 'b');
        assert_eq!(au_milieu(&['r', 'u', 's', 't', '!']), 's');
    }
}
