use taches::{TaskList, Priority, TaskError};

#[test]
fn save() {
    let mut l = TaskList::new();
    l.add("Buy bread", Priority::High);
    l.add("Learn Rust", Priority::Low);
    l.finish(1).unwrap();
    assert_eq!(l.to_text(), "1|x|high|Buy bread\n2| |low|Learn Rust\n");
}

#[test]
fn round_trip() {
    let text = "3|x|normal|Read | a book\n\n7| |high|Code\n";
    let mut l = TaskList::from_text(text).unwrap();
    assert_eq!(l.get(3).unwrap().title, "Read | a book");
    assert!(l.get(3).unwrap().done);
    assert_eq!(l.get(7).unwrap().priority, Priority::High);
    assert_eq!(l.add("Next one", Priority::Low), 8);
    let reread = TaskList::from_text(&l.to_text()).unwrap();
    assert_eq!(reread.stats(), (1, 3));
}

#[test]
fn invalid_lines() {
    assert_eq!(TaskList::from_text("1|x|high|ok\nnonsense").unwrap_err(), TaskError::InvalidLine(2));
    assert_eq!(TaskList::from_text("abc| |high|t").unwrap_err(), TaskError::InvalidLine(1));
    assert_eq!(TaskList::from_text("1|?|high|t").unwrap_err(), TaskError::InvalidLine(1));
    assert_eq!(TaskList::from_text("1| |urgent|t").unwrap_err(), TaskError::InvalidLine(1));
}
