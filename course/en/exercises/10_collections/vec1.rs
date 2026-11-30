// 🦀 vec1 — Vec<T>, the growable array
//
// `Vec<T>` is an array that can grow: `v.push(x)`, `v.len()`, `v[i]`…
// You create it with `Vec::new()` or the `vec![1, 2, 3]` macro.
//
// `doubles` returns a new vector with each element doubled.
// Two errors hide here (read the compiler messages carefully).

fn doubles(v: &[i32]) -> Vec<i32> {
    let resultat = Vec::new();
    for x in v {
        resultat.push(x * 2);
    }
    resultat
}

fn main() {
    println!("{:?}", doubles(&[1, 2, 3]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double() {
        assert_eq!(doubles(&[1, 2, 3]), vec![2, 4, 6]);
        assert_eq!(doubles(&[]), Vec::<i32>::new());
    }
}
