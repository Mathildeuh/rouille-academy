// 🦀 emprunt3 — The borrow checker's golden rule
//
// At any given moment, you can have:
//   - EITHER as many `&` references (reading) as you like,
//   - OR ONE SINGLE `&mut` reference (writing).
// Never both at the same time.
//
// Here, `premier` (first) reads the vector while we try to modify it.
// Rearrange the code (without clone) so the reading is over
// before the modification: the returned value must stay the same.

fn ajouter_et_lire_premier() -> (i32, usize) {
    let mut nombres = vec![10, 20, 30];
    let premier = &nombres[0];
    nombres.push(40);
    (*premier, nombres.len())
}

fn main() {
    println!("{:?}", ajouter_et_lire_premier());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premier_et_taille() {
        assert_eq!(ajouter_et_lire_premier(), (10, 4));
    }
}
