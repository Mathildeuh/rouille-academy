use taches::{TaskList, Priority, TaskError};

#[test]
fn add_and_read() {
    let mut l = TaskList::new();
    let a = l.add("Buy bread", Priority::High);
    let b = l.add("Learn Rust", Priority::Normal);
    assert_eq!((a, b), (1, 2));
    let t = l.get(2).expect("task 2 exists");
    assert_eq!(t.title, "Learn Rust");
    assert!(!t.done);
    assert!(l.get(3).is_none());
}

#[test]
fn finish() {
    let mut l = TaskList::new();
    let id = l.add("Tidy up", Priority::Low);
    assert_eq!(l.finish(id), Ok(()));
    assert!(l.get(id).unwrap().done);
    assert_eq!(l.finish(id), Err(TaskError::AlreadyDone(id)));
    assert_eq!(l.finish(99), Err(TaskError::NotFound(99)));
}

#[test]
fn remove_and_remaining() {
    let mut l = TaskList::new();
    l.add("A", Priority::Low);
    l.add("B", Priority::Low);
    l.add("C", Priority::Low);
    l.finish(1).unwrap();
    let b = l.remove(2).unwrap();
    assert_eq!(b.title, "B");
    assert_eq!(l.remove(2), Err(TaskError::NotFound(2)));
    let titles: Vec<&str> = l.remaining().iter().map(|t| t.title.as_str()).collect();
    assert_eq!(titles, vec!["C"]);
    // ids are never reused
    assert_eq!(l.add("D", Priority::Low), 4);
}
