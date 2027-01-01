use std::sync::{Arc, Mutex};

use futures_util::StreamExt;
use tokio::{net::TcpListener, sync::mpsc::{self, Sender}, task::JoinSet};
use tokio_tungstenite::{accept_async, tungstenite::{self}};
use ttt_core::{Player, Timer, comm::{ClientHello, ClientKey, ClientMessage, HostRole, JoinMatchError, MatchCode, MatchKey, ServerHello, ServerMessage}};

use crate::{timer::timekeeper, types::{Client, Clients, Connection, Match, MatchCodes, MatchState, Matches, Source, TimerState}};

mod types;
mod timer;

struct State {
    tx: Sender<Message>,
    clients: Clients,
    matches: Matches,
    match_codes: MatchCodes,
}

pub enum Message {
    NewConnection(Connection, ClientHello),
    ConnectionLost(ClientKey),
    ClientMessage(ClientKey, ClientMessage),
}

async fn new_connections_listener(tx:Sender<Message>) {
    let listener = TcpListener::bind("127.0.0.1:8032").await.unwrap();
    loop {
        let Ok((stream, addr)) = listener.accept().await else { continue };
        let Ok(ws) = accept_async(stream).await else { continue };
        tokio::spawn(connection_establisher(Connection { ws, addr }, tx.clone()));
    }
}

async fn connection_establisher(mut connection:Connection, tx:Sender<Message>) {
    while let Some(Ok(message)) = connection.ws.next().await {
        match message {
            tungstenite::Message::Binary(b) => {
                if let Ok(hello) = postcard::from_bytes(&*b) {
                    tx.send(Message::NewConnection(connection, hello)).await.unwrap();
                    return
                }
            },
            _ => {},
        }
    }
}

async fn client_listener(mut source:Source, key:ClientKey, tx:Sender<Message>) {
    while let Some(Ok(message)) = source.next().await {
        match message {
            tungstenite::Message::Binary(b) => {
                if let Ok(message) = postcard::from_bytes(&*b) {
                    tx.send(Message::ClientMessage(key, message)).await.unwrap();
                }
            },
            _ => {}
        }
    }
    tx.send(Message::ConnectionLost(key)).await.unwrap();
}

#[tokio::main]
async fn main() -> std::io::Result<!> {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<Message>(256);
    let mut state = State {
        tx,
        clients: Clients::with_key(),
        matches: Matches::with_key(),
        match_codes: MatchCodes::new(),
    };

    let tx = state.tx.clone();
    tokio::spawn(new_connections_listener(tx));

    loop {
        if let Some(message) = rx.recv().await {
            state.handle_message(message).await;
        }
    }
}

impl State {
    async fn handle_message(&mut self, message:Message) {
        match message {
            Message::NewConnection(connection, hello) => {
                let addr = connection.addr.clone();
                let (response, Some((key, source)))
                    = self.handle_client_hello(connection, hello).await else { return };
                tokio::spawn(client_listener(source, key, self.tx.clone()));
                self.clients[key].send(response, &mut self.tx).await;
                let client_count = self.clients.len();
                println!("conn: {addr}; clients: {client_count}");
            },
            Message::ConnectionLost(key) => {
                if let Some(client) = self.clients.remove(key) {
                    let addr = client.addr;
                    let client_count = self.clients.len();
                    println!("disc: {addr}; clients: {client_count}");
                    self.kick_from_match(key, client.current_match).await;
                }
            },
            Message::ClientMessage(client, message) => {
                if let Some(response) = self.handle_client_message(client, message).await
                    && let Some(client) = self.clients.get_mut(client) {
                    client.send(response, &mut self.tx).await;
                }
            },
        }
    }

    async fn kick_from_match(&mut self, key:ClientKey, current_match:MatchKey) {
        let this_match = &mut self.matches[current_match];
        if this_match.player_x == Some(key) { this_match.player_x = None }
        else if this_match.player_o == Some(key) { this_match.player_o = None }
        else { this_match.watchers.retain(|k| *k != key) }
    }

    async fn handle_client_hello(&mut self, connection:Connection, hello:ClientHello) -> (ServerHello, Option<(ClientKey, Source)>) {
        let Connection { ws, addr } = connection;
        let (sink, source) = ws.split();
        let (response, key) = match hello {
            ClientHello::CreateMatch(settings) => {
                let code = new_match_code(&mut self.match_codes);
                let role = match settings.role {
                    HostRole::Fixed(player) => player,
                    HostRole::Random => if rand::random() { Player::X } else { Player::O },
                };
                let current_match = self.matches.insert_with_key(|key| {
                    Match {
                        key, code, player_x: None, player_o: None, watchers: vec![],
                        state: MatchState::NotStarted, host: role,
                        settings,
                    }
                });
                let client = self.clients.insert_with_key(|key| {
                    Client { key, addr, sink, current_match, current_role: Some(role) }
                });
                let this_match = &mut self.matches[current_match];
                *this_match.player(role) = Some(client);
                (ServerHello::CreateMatch(self.matches[current_match].info()), client)
            },
            ClientHello::JoinMatch(code) => {
                let Some(current_match) = self.match_codes.get(&code).copied() else {
                    return (ServerHello::JoinMatch(Err(JoinMatchError::WrongCode)), None)
                };
                let this_match = &mut self.matches[current_match];
                let role = if this_match.player_x.is_none() { Player::X }
                else if this_match.player_o.is_none() { Player::O }
                else {
                    return (ServerHello::JoinMatch(Err(JoinMatchError::MatchFull)), None)
                };
                let client = self.clients.insert_with_key(|key| {
                    Client { key, addr, sink, current_match, current_role: Some(role) }
                });
                *this_match.player(role) = Some(client);
                (ServerHello::JoinMatch(Ok(this_match.info())), client)
            },
            ClientHello::WatchMatch(code) => {
                let Some(current_match) = self.match_codes.get(&code).copied() else {
                    return (ServerHello::WatchMatch(None), None)
                };
                let this_match = &mut self.matches[current_match];
                let client = self.clients.insert_with_key(|key| {
                    Client { key, addr, sink, current_match, current_role: None }
                });
                this_match.watchers.push(client);
                (ServerHello::WatchMatch(Some(this_match.info())), client)
            },
        };
        (response, Some((key, source)))
    }

    async fn handle_client_message(&mut self, client:ClientKey, message:ClientMessage) -> Option<ServerMessage> {
        let client = self.clients.get_mut(client)?;
        let this_match = &mut self.matches[client.current_match];
        match message {
            ClientMessage::Error(e) => {
                println!("client error: {e}");
                None
            },
            ClientMessage::StartMatch => {
                let host = this_match.host;
                if Some(client.key) != *this_match.player(host) { return None };
                let Some(other) = this_match.player(host.other()) else { return None };
                let other = &mut self.clients[*other];
                match this_match.state {
                    MatchState::NotStarted => {
                        this_match.state = MatchState::Started(this_match.settings.timer.map(|time| {
                            let timer = Arc::new(Mutex::new(Timer::new(time)));
                            let (tx, rx) = mpsc::channel(256);
                            let mut handle = JoinSet::new();
                            handle.spawn(timekeeper(rx, timer.clone()));
                            TimerState { timer, timekeeper: handle, tx }
                        }));
                        other.send(ServerMessage::StartMatch, &mut self.tx);
                        Some(ServerMessage::StartMatch)
                    },
                    MatchState::Started(..) => None,
                }
            }
        }
    }
}

fn new_match_code(match_codes: &mut MatchCodes) -> MatchCode {
    loop {
        let code = MatchCode(rand::random_range(0..=9999));
        if match_codes.get(&code).is_some() { continue; }
        break code;
    }
}

