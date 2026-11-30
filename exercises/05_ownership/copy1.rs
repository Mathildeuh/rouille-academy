// 🦀 copy1 — Copy et Clone
//
// Les petits types simples (entiers, f64, bool, char…) implémentent `Copy` :
// ils sont copiés au lieu d'être déplacés. Une struct peut aussi l'être si
// on le demande : `#[derive(Clone, Copy)]`… à condition que TOUS ses champs
// soient eux-mêmes Copy.
//
// Fais compiler ce code en rendant `Point` copiable (une seule ligne à changer).

#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn deplacer(p: Point, dx: i32) -> Point {
    Point { x: p.x + dx, y: p.y }
}

fn trajet() -> (Point, Point) {
    let depart = Point { x: 0, y: 0 };
    let arrivee = deplacer(depart, 5);
    (depart, arrivee)
}

fn main() {
    println!("{:?}", trajet());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depart_intact() {
        let (a, b) = trajet();
        assert_eq!(a, Point { x: 0, y: 0 });
        assert_eq!(b, Point { x: 5, y: 0 });
    }
}
