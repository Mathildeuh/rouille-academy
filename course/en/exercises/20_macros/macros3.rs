// 🦀 macros3 — A macro to build a HashMap
//
// Create the `dico!` macro that builds a HashMap from
// `key => value` pairs:
//     let m = dico! { "un" => 1, "deux" => 2 };
//
// Pattern to capture: `$( $k:expr => $v:expr ),* $(,)?`
// The generated code is a BLOCK that creates a map, fills it and returns it:
//     {{ let mut m = ::std::collections::HashMap::new(); $( m.insert($k, $v); )* m }}

// TODO: macro_rules! dico { ... }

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
