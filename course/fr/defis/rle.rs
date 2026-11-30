// ⏱️ Défi : Compression RLE
//
// Le « Run-Length Encoding » remplace les répétitions par leur nombre :
//     "aaabccdddd" → "3a1b2c4d"

fn compresser(s: &str) -> String {
    todo!()
}

fn main() {
    println!("{}", compresser("aaabccdddd"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compresse() {
        assert_eq!(compresser("aaabccdddd"), "3a1b2c4d");
        assert_eq!(compresser("abc"), "1a1b1c");
        assert_eq!(compresser(""), "");
        assert_eq!(compresser("🦀🦀"), "2🦀");
        assert_eq!(compresser("aaaaaaaaaaaab"), "12a1b");
    }
}
