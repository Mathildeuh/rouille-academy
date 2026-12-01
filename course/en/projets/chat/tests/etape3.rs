use chat::{Delivery, Server};

fn delivery(to: u32, text: &str) -> Delivery {
    Delivery { to, text: text.into() }
}

/// Three clients: ferris and bob in #rust, carla in #lobby.
fn server() -> Server {
    let mut s = Server::new();
    for (name, room) in [("ferris", "#rust"), ("carla", "#lobby"), ("bob", "#rust")] {
        let id = s.connect();
        s.handle(id, &format!("/nick {name}"));
        s.handle(id, &format!("/join {room}"));
    }
    s
}

#[test]
fn a_message_goes_to_the_others_in_the_room() {
    let mut s = server();
    assert_eq!(s.handle(1, "hi crabs"), vec![delivery(3, "[#rust] ferris: hi crabs")]);
    assert_eq!(s.handle(2, "anyone here?"), vec![]);
}

#[test]
fn deliveries_are_sorted() {
    let mut s = server();
    s.handle(2, "/join #rust");
    assert_eq!(s.handle(3, "hello"), vec![delivery(1, "[#rust] bob: hello"), delivery(2, "[#rust] bob: hello")]);
}

#[test]
fn private_message() {
    let mut s = server();
    assert_eq!(s.handle(2, "/msg ferris are you there?"), vec![delivery(1, "(private) carla: are you there?")]);
    assert_eq!(s.handle(2, "/msg zoe hi"), vec![delivery(2, "! nobody is called zoe")]);
}

#[test]
fn quitting() {
    let mut s = server();
    assert_eq!(s.handle(1, "/quit"), vec![delivery(3, "* ferris left")]);
    assert_eq!(s.nick(1), None);
    assert_eq!(s.members("#rust"), vec!["bob"]);
    // gone: nothing goes through anymore
    assert_eq!(s.handle(1, "I'm back"), vec![]);
    // and the nickname is free
    let id = s.connect();
    assert_eq!(id, 4);
    assert_eq!(s.handle(id, "/nick ferris"), vec![delivery(4, "* you are now ferris")]);
}
