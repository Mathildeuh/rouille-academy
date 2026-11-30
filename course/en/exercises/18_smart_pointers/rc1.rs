// 🦀 rc1 — Rc<T>: several owners
//
// `Rc<T>` (Reference Counted) lets SEVERAL variables own the
// same value. `Rc::clone(&x)` doesn't copy the data: it increments a
// counter. The value is freed when the last owner goes away.
//
// Two teams share the same field. Make the code compile
// using `Rc<Field>` and `Rc::clone`.

use std::rc::Rc;

#[derive(Debug)]
struct Field {
    name: String,
}

struct Team {
    name: String,
    field: Field,
}

fn create_teams() -> (Team, Team) {
    let stadium = Field { name: "Ferris Stadium".into() };
    let a = Team { name: "Crabs".into(), field: stadium };
    let b = Team { name: "Lobsters".into(), field: stadium };
    (a, b)
}

fn main() {
    let (a, b) = create_teams();
    println!("{} and {} play at {}", a.name, b.name, a.field.name);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_field() {
        let (a, b) = create_teams();
        assert_eq!(a.field.name, "Ferris Stadium");
        assert!(Rc::ptr_eq(&a.field, &b.field), "both teams must share THE SAME field");
        assert_eq!(Rc::strong_count(&a.field), 2);
    }
}
