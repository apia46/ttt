use std::{collections::HashMap, net::SocketAddr};

use futures_util::{SinkExt, StreamExt, stream::{SplitSink, SplitStream}};
use slotmap::{SlotMap, new_key_type};
use tokio::{net::{TcpListener, TcpStream}, sync::mpsc::Sender};
use tokio_tungstenite::{WebSocketStream, accept_async, tungstenite::{self}};
use ttt_core::comm::{ClientMessage, RoomCode, RoomInfo, RoomKey, ServerMessage};

struct Connection {
    ws: WebSocketStream<TcpStream>,
    addr: SocketAddr,
}

#[derive(Debug)]
struct Room {
    key: RoomKey,
    code: RoomCode,
    players: Vec<ClientKey>,
}

new_key_type! { struct ClientKey; }

#[derive(Debug)]
struct Client {
    key: ClientKey,
    addr: SocketAddr,
    sink: SplitSink<WebSocketStream<TcpStream>, tungstenite::Message>,
    room: Option<RoomKey>,
}

enum Message {
    NewConnection(Connection),
    ConnectionLost(ClientKey),
    ClientMessage(ClientKey, ClientMessage),
}

type RoomCodes = HashMap<RoomCode, RoomKey>;

struct State {
    tx: Sender<Message>,
    rooms: SlotMap<RoomKey, Room>,
    room_codes: RoomCodes,
    clients: SlotMap<ClientKey, Client>,
}

async fn new_connections_listener(tx:Sender<Message>) {
    let listener = TcpListener::bind("127.0.0.1:8030").await.unwrap();
    loop {
        let Ok((stream, addr)) = listener.accept().await else { continue };
        let Ok(ws) = accept_async(stream).await else { continue };
        tx.send(Message::NewConnection(Connection { ws, addr })).await.unwrap();
    }
}

async fn client_listener(mut source:SplitStream<WebSocketStream<TcpStream>>, key:ClientKey, tx:Sender<Message>) {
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
    let mut state = State { tx, rooms: Default::default(), room_codes: Default::default(), clients: Default::default() };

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
            Message::NewConnection(connection) => {
                let Connection { ws, addr } = connection;
                let (sink, source) = ws.split();
                let key = self.clients.insert_with_key(|key| Client { key, addr, sink, room: None });
                tokio::spawn(client_listener(source, key, self.tx.clone()));
                let client_count = self.clients.len();
                println!("conn: {addr}; clients: {client_count}");
            },
            Message::ConnectionLost(key) => {
                if let Some(client) = self.clients.remove(key) {
                    let addr = client.addr;
                    let client_count = self.clients.len();
                    println!("disc: {addr}; clients: {client_count}");
                    if let Some(room_key) = client.room && let Some(room) = self.rooms.get_mut(room_key) {
                        room.players.extract_if(.., |k| *k == key).for_each(drop);
                    }
                }
            },
            Message::ClientMessage(client, message) => {
                if let Some(response) = self.handle_client_message(client, message)
                    && let Some(client) = self.clients.get_mut(client) {
                    let bytes = (postcard::to_stdvec(&response).unwrap()).into();
                    if client.sink.send(tungstenite::Message::Binary(bytes)).await.is_err() {
                        self.tx.send(Message::ConnectionLost(client.key)).await.unwrap();
                    }
                }
            },
        }
    }

    fn handle_client_message(&mut self, client:ClientKey, message:ClientMessage) -> Option<ServerMessage> {
        let client = self.clients.get_mut(client)?;
        match message {
            ClientMessage::NewRoom => {
                let code = new_room_code(&mut self.room_codes);
                let key = self.rooms.insert_with_key(|key| Room { key, code, players: vec![client.key] });
                let room = self.rooms.get(key).unwrap();
                self.room_codes.insert(code, key);
                client.room = Some(key);
                println!("room created at {code:?}, {key:?}");
                Some(ServerMessage::RoomCreated(room_info(room)))
            },
            ClientMessage::JoinRoom(code) => {
                let Some(room) = self.room_codes.get(&code).and_then(|key| self.rooms.get_mut(*key))
                else { return Some(ServerMessage::Error("Room not found".into())) };
                if room.players.contains(&client.key) { return Some(ServerMessage::Error("Already in that room".into())) }
                client.room = Some(room.key);
                room.players.push(client.key);
                Some(ServerMessage::RoomJoined(room_info(room)))
            },
            ClientMessage::LeaveRoom => {
                let Some(room_key) = client.room else { return Some(ServerMessage::Error("Not in a room".into())) };
                let Some(room) = self.rooms.get_mut(room_key) else {return Some(ServerMessage::Error("Room doesn't exist".into())) };
                client.room = None;
                room.players.extract_if(.., |k| *k == client.key).for_each(drop);
                if room.players.len() == 0 {
                    let room = self.rooms.remove(room_key).unwrap();
                    self.room_codes.remove(&room.code);
                }
                Some(ServerMessage::LeftRoom)
            }
            ClientMessage::Error(e) => {
                println!("client error: {e}");
                None
            }
        }
    }
}

fn room_info(room:&Room) -> RoomInfo {
    RoomInfo { key: room.key, code: room.code }
}

fn new_room_code(room_codes: &mut RoomCodes) -> RoomCode {
    loop {
        let code = RoomCode(rand::random_range(0..=9999));
        if room_codes.get(&code).is_some() { continue; }
        break code;
    }
}

