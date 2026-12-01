# 💬 Season 2: the chat server

Second open project: the core of an IRC-style chat server. Clients connect, pick a nickname, join rooms and talk to each other.

No network here: the server receives lines of text and returns the list of messages to send (`Vec<Delivery>`). All the logic can be tested without opening a single port.

Code: `projets/chat/src/lib.rs`, tests: `projets/chat/tests/`.

## Step 1: the commands

`parse(line)` turns what a client types into a `Command`: `/nick`, `/join`, `/msg`, `/quit`, or a plain message. `strip_prefix('/')` and `split_once(' ')` do most of the work:

```rust
let Some(rest) = line.strip_prefix('/') else {
    return Ok(Command::Message(line.to_string()));
};
```

## Step 2: the clients

The `Server` keeps its clients (nickname and room): choosing its fields is up to you. A `BTreeMap<ClientId, Client>` keeps them sorted by id, which makes the order of deliveries predictable.

A nickname is unique: before accepting it, check that no **other** client has it.

## Step 3: the routing

Who gets what? A message goes to the other clients in the same room, a `/msg` to a single person, and a `/quit` tells the room. Mind the borrow checker: reading `self.clients` while changing it does not compile. Copy what you need first (the nickname, the room), then change it.

> 🏁 Bonus: the real server. A `std::net::TcpListener`, one thread per client and a shared `Arc<Mutex<Server>>`: each line received goes through `handle`, and each `Delivery` goes out on the right connection. Try it with `telnet localhost 6667`.
