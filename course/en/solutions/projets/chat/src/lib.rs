//! 💬 Open project: the chat server (solution)

use std::collections::BTreeMap;

// ---------------------------------------------------------------- step 1

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Nick(String),
    Join(String),
    Private { to: String, text: String },
    Quit,
    Message(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum CommandError {
    Empty,
    Unknown(String),
    MissingArgument(String),
    InvalidRoom(String),
}

pub fn parse(line: &str) -> Result<Command, CommandError> {
    let line = line.trim();
    if line.is_empty() {
        return Err(CommandError::Empty);
    }
    let Some(rest) = line.strip_prefix('/') else {
        return Ok(Command::Message(line.to_string()));
    };
    let (name, arg) = match rest.split_once(' ') {
        Some((n, a)) => (n, a.trim()),
        None => (rest, ""),
    };
    let missing = || CommandError::MissingArgument(name.to_string());
    match name {
        "nick" => arg.split_whitespace().next().map(|n| Command::Nick(n.to_string())).ok_or_else(missing),
        "join" => {
            let room = arg.split_whitespace().next().ok_or_else(missing)?;
            if room.len() > 1 && room.starts_with('#') {
                Ok(Command::Join(room.to_string()))
            } else {
                Err(CommandError::InvalidRoom(room.to_string()))
            }
        }
        "msg" => match arg.split_once(' ') {
            Some((to, text)) if !text.trim().is_empty() => Ok(Command::Private { to: to.to_string(), text: text.trim().to_string() }),
            _ => Err(missing()),
        },
        "quit" => Ok(Command::Quit),
        other => Err(CommandError::Unknown(other.to_string())),
    }
}

// ---------------------------------------------------------------- step 2

pub type ClientId = u32;

#[derive(Debug, Clone, PartialEq)]
pub struct Delivery {
    pub to: ClientId,
    pub text: String,
}

fn delivery(to: ClientId, text: impl Into<String>) -> Delivery {
    Delivery { to, text: text.into() }
}

struct Client {
    nick: String,
    room: String,
}

pub struct Server {
    next: ClientId,
    clients: BTreeMap<ClientId, Client>,
}

impl Server {
    pub fn new() -> Self {
        Server { next: 1, clients: BTreeMap::new() }
    }

    pub fn connect(&mut self) -> ClientId {
        let id = self.next;
        self.next += 1;
        self.clients.insert(id, Client { nick: format!("guest{id}"), room: "#lobby".to_string() });
        id
    }

    pub fn nick(&self, client: ClientId) -> Option<&str> {
        self.clients.get(&client).map(|c| c.nick.as_str())
    }

    pub fn room(&self, client: ClientId) -> Option<&str> {
        self.clients.get(&client).map(|c| c.room.as_str())
    }

    pub fn members(&self, room: &str) -> Vec<String> {
        let mut v: Vec<String> = self.clients.values().filter(|c| c.room == room).map(|c| c.nick.clone()).collect();
        v.sort();
        v
    }

    pub fn handle(&mut self, client: ClientId, line: &str) -> Vec<Delivery> {
        if !self.clients.contains_key(&client) {
            return vec![];
        }
        let command = match parse(line) {
            Ok(c) => c,
            Err(CommandError::Empty) => return vec![],
            Err(CommandError::Unknown(n)) => return vec![delivery(client, format!("! unknown command: /{n}"))],
            Err(CommandError::MissingArgument(n)) => return vec![delivery(client, format!("! missing argument for /{n}"))],
            Err(CommandError::InvalidRoom(r)) => return vec![delivery(client, format!("! invalid room: {r}"))],
        };
        match command {
            Command::Nick(n) => {
                if self.clients.iter().any(|(id, c)| *id != client && c.nick == n) {
                    return vec![delivery(client, format!("! nickname already taken: {n}"))];
                }
                self.clients.get_mut(&client).unwrap().nick = n.clone();
                vec![delivery(client, format!("* you are now {n}"))]
            }
            Command::Join(r) => {
                self.clients.get_mut(&client).unwrap().room = r.clone();
                vec![delivery(client, format!("* you joined {r}"))]
            }
            // ------------------------------------------------ step 3
            Command::Message(text) => {
                let me = &self.clients[&client];
                let line = format!("[{}] {}: {}", me.room, me.nick, text);
                self.clients
                    .iter()
                    .filter(|(id, c)| **id != client && c.room == me.room)
                    .map(|(id, _)| delivery(*id, line.clone()))
                    .collect()
            }
            Command::Private { to, text } => {
                let me = self.clients[&client].nick.clone();
                match self.clients.iter().find(|(_, c)| c.nick == to) {
                    Some((id, _)) => vec![delivery(*id, format!("(private) {me}: {text}"))],
                    None => vec![delivery(client, format!("! nobody is called {to}"))],
                }
            }
            Command::Quit => {
                let gone = self.clients.remove(&client).unwrap();
                self.clients
                    .iter()
                    .filter(|(_, c)| c.room == gone.room)
                    .map(|(id, _)| delivery(*id, format!("* {} left", gone.nick)))
                    .collect()
            }
        }
    }
}

impl Default for Server {
    fn default() -> Self {
        Server::new()
    }
}
