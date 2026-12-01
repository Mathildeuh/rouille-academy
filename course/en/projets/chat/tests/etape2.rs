use chat::{Delivery, Server};

fn delivery(to: u32, text: &str) -> Delivery {
    Delivery { to, text: text.into() }
}

#[test]
fn connecting() {
    let mut s = Server::new();
    assert_eq!(s.connect(), 1);
    assert_eq!(s.connect(), 2);
    assert_eq!(s.nick(2), Some("guest2"));
    assert_eq!(s.room(1), Some("#lobby"));
    assert_eq!(s.members("#lobby"), vec!["guest1", "guest2"]);
    assert_eq!(s.nick(9), None);
}

#[test]
fn unique_nickname() {
    let mut s = Server::new();
    let a = s.connect();
    let b = s.connect();
    assert_eq!(s.handle(a, "/nick ferris"), vec![delivery(a, "* you are now ferris")]);
    assert_eq!(s.handle(b, "/nick ferris"), vec![delivery(b, "! nickname already taken: ferris")]);
    assert_eq!(s.nick(b), Some("guest2"));
    // taking your own nickname again is fine
    assert_eq!(s.handle(a, "/nick ferris"), vec![delivery(a, "* you are now ferris")]);
}

#[test]
fn rooms() {
    let mut s = Server::new();
    let a = s.connect();
    let b = s.connect();
    s.handle(b, "/nick bob");
    assert_eq!(s.handle(b, "/join #rust"), vec![delivery(b, "* you joined #rust")]);
    assert_eq!(s.room(b), Some("#rust"));
    assert_eq!(s.members("#rust"), vec!["bob"]);
    assert_eq!(s.members("#lobby"), vec!["guest1"]);
    let _ = a;
}

#[test]
fn errors_go_to_the_client() {
    let mut s = Server::new();
    let a = s.connect();
    assert_eq!(s.handle(a, "/dance"), vec![delivery(a, "! unknown command: /dance")]);
    assert_eq!(s.handle(a, "/nick"), vec![delivery(a, "! missing argument for /nick")]);
    assert_eq!(s.handle(a, "/join rust"), vec![delivery(a, "! invalid room: rust")]);
    assert_eq!(s.handle(a, "   "), vec![]);
    assert_eq!(s.handle(42, "/nick ghost"), vec![]);
}
