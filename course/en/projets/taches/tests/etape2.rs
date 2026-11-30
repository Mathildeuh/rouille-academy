use taches::{TaskList, Priority};

fn example() -> TaskList {
    let mut l = TaskList::new();
    l.add("Read the Rust docs", Priority::Normal); // 1
    l.add("Pay the rent", Priority::High); // 2
    l.add("Water the plants", Priority::Low); // 3
    l.add("Write RUST tests", Priority::High); // 4
    l.add("Let the cat out", Priority::Normal); // 5
    l.finish(5).unwrap();
    l
}

#[test]
fn sort_by_priority() {
    let l = example();
    let ids: Vec<u32> = l.by_priority().iter().map(|t| t.id).collect();
    assert_eq!(ids, vec![2, 4, 1, 3]);
}

#[test]
fn search_ignores_case() {
    let l = example();
    let ids: Vec<u32> = l.search("rust").iter().map(|t| t.id).collect();
    assert_eq!(ids, vec![1, 4]);
    assert!(l.search("python").is_empty());
}

#[test]
fn statistics() {
    assert_eq!(example().stats(), (1, 5));
    assert_eq!(TaskList::new().stats(), (0, 0));
}
