// 🦀 macros3 — A macro to build a HashMap (solution)

macro_rules! dict {
    ( $( $k:expr => $v:expr ),* $(,)? ) => {{
        #[allow(unused_mut)]
        let mut m = ::std::collections::HashMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}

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
