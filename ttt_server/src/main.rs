use std::collections::{HashMap, HashSet};

use enum_ref::EnumRef;
use futures_util::StreamExt;
use tokio::{net::TcpListener, sync::mpsc::Sender};
use tokio_tungstenite::{accept_async, tungstenite::{self}};
use ttt_core::comm::{ClientHello, ClientKey, ClientMessage, RoomCode, RoomKey, ServerHello, ServerMessage, ServerMessageRef};
use uuid::Uuid;

use crate::{names::random_name, types::{Account, Accounts, Client, Clients, Connection, Match, Matches, Room, RoomCodes, Rooms, Source}};

mod types;
mod names;

struct State {
    tx: Sender<Message>,
    rooms: Rooms,
    room_codes: RoomCodes,
    accounts: Accounts,
    clients: Clients,
    matches: Matches,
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
        tx, rooms: Rooms::with_key(), room_codes: RoomCodes::new(),
        clients: Clients::with_key(), matches: Matches::with_key(),
        accounts: Accounts::with_key()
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
                let (response, source) = self.handle_client_hello(connection, hello).await;
                let Some(info) = response.player_info() else { return };
                tokio::spawn(client_listener(source, info.key, self.tx.clone()));
                self.clients[info.key].send(response, &mut self.tx).await;
                let client_count = self.clients.len();
                println!("conn: {addr}; clients: {client_count}");
            },
            Message::ConnectionLost(key) => {
                if let Some(client) = self.clients.get_mut(key) {
                    let key = client.key;
                    let addr = client.addr;
                    let client_count = self.clients.len();
                    println!("disc: {addr}; clients: {client_count}");
                    self.kick_from_room(key).await;
                }
            },
            Message::ClientMessage(client, message) => {
                if let Some(response) = self.handle_client_message(client, message).await
                    && let Some(client) = self.clients.get_mut(client) {
                    client.send(response.as_ref(), &mut self.tx).await;
                }
            },
        }
    }

    async fn kick_from_room(&mut self, client:ClientKey) -> Option<()> {
        let client = self.clients.get_mut(client)?;
        let account = &mut self.accounts[client.account];
        let room = self.rooms.get_mut(account.room.take()?)?;
        let count = room.players.extract_if(.., |k| *k == client.key).count();
        match count {
            0 => return None,
            1 => {},
            c @ 2.. => { println!("weird: {client:?} was in room {c} times"); }
        }
        room.challenges.retain(|(c1, c2)| *c1 != client.key && *c2 != client.key);
        update_room_pred(room, |_| true, &mut self.clients, &mut self.accounts, &mut self.tx).await;
        if room.players.len() == 0 {
            let room = room.key;
            let room = self.rooms.remove(room).unwrap();
            self.room_codes.remove(&room.code);
        }
        Some(())
    }

    async fn handle_client_hello(&mut self, connection:Connection, hello:ClientHello) -> (ServerHello, Source) {
        let Connection { ws, addr } = connection;
        let (sink, source) = ws.split();
        (match hello {
            ClientHello::CreateAccount => {
                let reconnect_id = Uuid::new_v4();
                let key = self.clients.insert_with_key(|key| {
                    let account = self.accounts.insert_with_key(|key|
                        Account::new(key, random_name().into(), reconnect_id)
                    );
                    Client { key, account, addr, sink }
                });
                let client = &self.clients[key];
                let account = &self.accounts[client.account];
                ServerHello::AccountCreated(client.info(account), reconnect_id)
            },
            ClientHello::Reconnect(account, reconnect_id) => {
                ServerHello::ReconnectAttempted('a: {
                    let Some(account) = self.accounts.get(account) else { break 'a None };
                    if account.reconnect_id != reconnect_id { break 'a None }
                    let key = self.clients.insert_with_key(|key|
                        Client { key, account: account.key, addr, sink }
                    );
                    Some((self.clients[key].info(account), reconnect_id))
                })
            }
        }, source)
    }

    async fn handle_client_message(&mut self, client:ClientKey, message:ClientMessage) -> Option<ServerMessage> {
        let client = self.clients.get_mut(client)?;
        let account = &mut self.accounts[client.account];
        match message {
            ClientMessage::CreateRoom => {
                let code = new_room_code(&mut self.room_codes);
                let key = self.rooms.insert_with_key(|key| Room {
                    key, code, players: vec![client.key], challenges: HashSet::new(),
                });
                let mut room = &self.rooms[key];
                self.room_codes.insert(code, key);
                if let Some(_) = account.room.take() {
                    let account = client.account;
                    let client = client.key;
                    self.kick_from_room(client).await;
                    self.accounts[account].room = Some(key);
                    room = &self.rooms[key];
                } else {
                    account.room = Some(key);
                }
                println!("room created at {code:?}, {key:?}");
                Some(ServerMessage::RoomCreated(room.info(&self.clients, &self.accounts)))
            },
            ClientMessage::JoinRoom(code) => {
                let Some(room) = self.room_codes.get(&code).and_then(|key| self.rooms.get_mut(*key))
                else { return Some(ServerMessage::RoomJoinAttempted(None)) };
                if room.players.contains(&client.key) { return Some(ServerMessage::Error("Already in that room".into())) }
                account.room = Some(room.key);
                room.players.push(client.key);

                let joiner = client.key;
                let info = room.info(&self.clients, &self.accounts);
                update_room_pred(room, |k| k != joiner, &mut self.clients, &mut self.accounts, &mut self.tx).await;
                Some(ServerMessage::RoomJoinAttempted(Some(info)))
            },
            ClientMessage::LeaveRoom => {
                let client = client.key;
                self.kick_from_room(client).await.and(Some(ServerMessage::LeftRoom))
            },
            ClientMessage::Challenge(who, what) => {
                let Some(room_key) = account.room else { return Some(ServerMessage::Error("Not in a room".into())) };
                let Some(room) = self.rooms.get_mut(room_key) else {return Some(ServerMessage::Error("Room doesn't exist".into())) };
                // if the challengee disconnected or something
                if room.players.iter().find(|k| **k == who).is_none() { return None }
                if client.key == who {return Some(ServerMessage::Error("Can't challenge yourself, silly".into())) }
                // reborrow disjointly; we just checked that they were different (could be faster with unsafe)
                let key = client.key;
                let Some([client, other]) = self.clients.get_disjoint_mut([key, who]) else { return Some(ServerMessage::Error("Challengee doesn't exist".into())) };
                if what {
                    if room.challenges.get(&(key, who)).is_some() { return None } // already challening
                    other.send(ServerMessageRef::ChallengedBy(&key, &true), &mut self.tx).await;
                    if room.challenges.remove(&(who, key)) {
                        client.send(ServerMessageRef::Challenged(&who, &true), &mut self.tx).await;
                        // two challenges received; start match
                        let match_key = self.matches.insert_with_key(|match_key| {
                            Match { key: match_key, players: [client.account, other.account] }
                        });
                        let new_match = &self.matches[match_key];
                        let info = new_match.info();
                        other.send(ServerMessageRef::EnterMatch(&info), &mut self.tx).await;
                        return Some(ServerMessage::EnterMatch(info));
                    } else { room.challenges.insert((key, who)); }
                } else {
                    if room.challenges.remove(&(key, who)) | room.challenges.remove(&(who, key)) {
                        other.send(ServerMessageRef::ChallengedBy(&key, &false), &mut self.tx).await;
                    }
                }
                Some(ServerMessage::Challenged(who, what))
            },
            ClientMessage::Error(e) => {
                println!("client error: {e}");
                None
            }
        }
    }
}

async fn update_room_pred(room:&Room, pred:impl Fn(ClientKey)->bool, clients:&mut Clients, accounts:&mut Accounts, tx:&mut Sender<Message>) {
    let info = room.info(clients, accounts);
    for player in &room.players {
        if !(pred)(*player) { continue; }
            clients[*player].send(ServerMessageRef::RoomUpdate(&info), tx).await;
        }
}

fn new_room_code(room_codes: &mut HashMap<RoomCode, RoomKey>) -> RoomCode {
    loop {
        let code = RoomCode(rand::random_range(0..=9999));
        if room_codes.get(&code).is_some() { continue; }
        break code;
    }
}

