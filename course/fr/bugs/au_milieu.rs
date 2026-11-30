// Bug du jour : Au milieu
//
// `au_milieu` renvoie la lettre du milieu de la liste.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

fn au_milieu(v: &[char]) -> char {
    let i: i32 = v.len() as i32 / 2;
    v[i]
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
