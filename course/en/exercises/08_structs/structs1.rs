// 🦀 structs1 — Defining a struct
//
// A struct groups named data:
//     struct Player { name: String, score: u32 }
//
// Define the struct `Character` with three fields:
//   - name : String
//   - life : u32
//   - level: u8
// so the rest of the code compiles.

// TODO: define `Character` here.

fn hero() -> Character {
    Character { name: String::from("Ferris"), life: 100, level: 1 }
}

fn main() {
    let h = hero();
    println!("{} has {} HP", h.name, h.life);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creation() {
        let h = hero();
        assert_eq!(h.name, "Ferris");
        assert_eq!(h.life, 100);
        assert_eq!(h.level, 1);
    }
}
