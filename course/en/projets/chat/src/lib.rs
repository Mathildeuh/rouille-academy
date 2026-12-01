//! 💬 Open project: the chat server
//!
//! The core of an IRC-style chat server, in 3 steps:
//!
//!   1. the commands: read `/nick`, `/join`, `/msg`, `/quit` or a message (enums, match, Result)
//!   2. the clients: unique nicknames and rooms (struct, BTreeMap)
//!   3. the routing: who gets what when someone talks, writes privately or leaves
//!
//! No network here: the server receives lines of text and returns the list of
//! messages to send. Plugging a real `TcpListener` into it is the lesson's bonus.

use std::collections::BTreeMap;

// ---------------------------------------------------------------- step 1

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// `/nick ferris`
    Nick(String),
    /// `/join #rust`
    Join(String),
    /// `/msg bob hi there`
    Private { to: String, text: String },
    /// `/quit`
    Quit,
    /// a line that does not start with `/`
    Message(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum CommandError {
    /// an empty line (or only spaces)
    Empty,
    /// `/dance` → `Unknown("dance")`
    Unknown(String),
    /// `/nick` without a nickname → `MissingArgument("nick")`
    MissingArgument(String),
    /// `/join rust` (a room starts with `#`) → `InvalidRoom("rust")`
    InvalidRoom(String),
}

/// Reads a line typed by a client. Spaces around the line do not count.
/// For `/msg`, both a recipient AND a text are needed, otherwise `MissingArgument("msg")`.
pub fn parse(line: &str) -> Result<Command, CommandError> {
    todo!("step 1")
}

// ---------------------------------------------------------------- step 2

pub type ClientId = u32;

/// A message to send to client `to`.
#[derive(Debug, Clone, PartialEq)]
pub struct Delivery {
    pub to: ClientId,
    pub text: String,
}

/// Your choice of fields! A `BTreeMap<ClientId, ...>` keeps the clients sorted
/// by id: handy so the deliveries always come out in the same order.
pub struct Server {
    // ...
}

impl Server {
    pub fn new() -> Self {
        todo!("step 2")
    }

    /// A new client: ids 1, 2, 3… Its nickname is "guest<id>" and it
    /// arrives in the "#lobby" room.
    pub fn connect(&mut self) -> ClientId {
        todo!("step 2")
    }

    pub fn nick(&self, client: ClientId) -> Option<&str> {
        todo!("step 2")
    }

    pub fn room(&self, client: ClientId) -> Option<&str> {
        todo!("step 2")
    }

    /// The nicknames of the clients in this room, sorted.
    pub fn members(&self, room: &str) -> Vec<String> {
        todo!("step 2")
    }

    /// Handles a line typed by `client` and returns the messages to send.
    ///
    /// Step 2:
    /// - unknown client or empty line: nothing;
    /// - errors, to the client themself: "! unknown command: /dance",
    ///   "! missing argument for /nick", "! invalid room: rust";
    /// - `/nick n`: "* you are now n", or "! nickname already taken: n";
    /// - `/join #r`: "* you joined #r".
    ///
    /// Step 3:
    /// - a message: "[#room] nick: text" to all the OTHER clients in the room;
    /// - `/msg n text`: "(private) nick: text" to n, or "! nobody is called n";
    /// - `/quit`: the client leaves, the others in the room get "* nick left".
    ///
    /// Deliveries are sorted by client id.
    pub fn handle(&mut self, client: ClientId, line: &str) -> Vec<Delivery> {
        todo!("steps 2 and 3")
    }
}
