// 🦀 macros3 — A macro to build a HashMap
//
// Create the `dict!` macro that builds a HashMap from
// `key => value` pairs:
//     let m = dict! { "one" => 1, "two" => 2 };
//
// Pattern to capture: `$( $k:expr => $v:expr ),* $(,)?`
// The generated code is a BLOCK that creates a map, fills it and returns it:
//     {{ let mut m = ::std::collections::HashMap::new(); $( m.insert($k, $v); )* m }}

// TODO: macro_rules! dict { ... }

fn main() {
    let m = dict! { "one" => 1, "two" => 2 };
    println!("{:?}", m.get("two"));
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    #[test]
    fn builds() {
        let m = dict! { "one" => 1, "two" => 2, "three" => 3, };
        assert_eq!(m.len(), 3);
        assert_eq!(m["two"], 2);
        let empty: HashMap<&str, i32> = dict! {};
        assert!(empty.is_empty());
    }
}
