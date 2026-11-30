// 🦀 macros3 — Une macro pour construire une HashMap (solution)

macro_rules! dico {
    ( $( $k:expr => $v:expr ),* $(,)? ) => {{
        #[allow(unused_mut)]
        let mut m = ::std::collections::HashMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}

fn main() {
    let m = dico! { "un" => 1, "deux" => 2 };
    println!("{:?}", m.get("deux"));
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    #[test]
    fn construit() {
        let m = dico! { "un" => 1, "deux" => 2, "trois" => 3, };
        assert_eq!(m.len(), 3);
        assert_eq!(m["deux"], 2);
        let vide: HashMap<&str, i32> = dico! {};
        assert!(vide.is_empty());
    }
}
