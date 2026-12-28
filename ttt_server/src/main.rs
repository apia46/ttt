use std::{collections::HashMap, net::SocketAddr};

use futures_util::{SinkExt, StreamExt, stream::{SplitSink, SplitStream}};
use slotmap::SlotMap;
use tokio::{net::{TcpListener, TcpStream}, sync::mpsc::Sender};
use tokio_rustls::{TlsAcceptor, rustls::{self, ServerConfig}};
use tokio_tungstenite::{WebSocketStream, accept_async, tungstenite::{self, Error}};
use ttt_core::comm::{ClientKey, ClientMessage, PlayerInfo, RoomCode, RoomInfo, RoomKey, ServerMessage};

use crate::names::random_name;

mod names;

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

#[derive(Debug)]
struct Client {
    key: ClientKey,
    name: String,
    addr: SocketAddr,
    sink: SplitSink<WebSocketStream<TcpStream>, tungstenite::Message>,
    room: Option<RoomKey>,
}

impl Client {
    async fn send(&mut self, message:&ServerMessage) -> Result<(), Error> {
        let bytes = (postcard::to_stdvec(message).unwrap()).into();
        self.sink.send(tungstenite::Message::Binary(bytes)).await
    }
}

enum Message {
    NewConnection(Connection),
    ConnectionLost(ClientKey),
    ClientMessage(ClientKey, ClientMessage),
}

type RoomCodes = HashMap<RoomCode, RoomKey>;
type Clients = SlotMap<ClientKey, Client>;

struct State {
    tx: Sender<Message>,
    rooms: SlotMap<RoomKey, Room>,
    room_codes: RoomCodes,
    clients: Clients,
}

async fn new_connections_listener(tx:Sender<Message>) {
    let listener = TcpListener::bind("127.0.0.1:8032").await.unwrap();
    /*let config = Arc::new(ServerConfig::builder_with_provider(rustls::crypto::ring::default_provider())
        .with_safe_default_protocol_versions().unwrap()
        .with_no_client_auth()
        .with_single_cert(, key_der)
    );*/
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
                let name = random_name();
                let key = self.clients.insert_with_key(|key| Client { key, name: name.into(), addr, sink, room: None });
                tokio::spawn(client_listener(source, key, self.tx.clone()));
                let client_count = self.clients.len();
                println!("conn: {addr}; clients: {client_count}");
            },
            Message::ConnectionLost(key) => {
                self.handle_client_message(key, ClientMessage::LeaveRoom).await;
                if let Some(client) = self.clients.remove(key) {
                    let addr = client.addr;
                    let client_count = self.clients.len();
                    println!("disc: {addr}; clients: {client_count}");
                }
            },
            Message::ClientMessage(client, message) => {
                if let Some(response) = self.handle_client_message(client, message).await
                    && let Some(client) = self.clients.get_mut(client) {
                    if client.send(&response).await.is_err() {
                        self.tx.send(Message::ConnectionLost(client.key)).await.unwrap();
                    }
                }
            },
        }
    }

    async fn handle_client_message(&mut self, client:ClientKey, message:ClientMessage) -> Option<ServerMessage> {
        let client = self.clients.get_mut(client)?;
        match message {
            ClientMessage::WhoAmI => {
                Some(ServerMessage::YouAre(client.info()))
            },
            ClientMessage::CreateRoom => {
                let code = new_room_code(&mut self.room_codes);
                let key = self.rooms.insert_with_key(|key| Room { key, code, players: vec![client.key] });
                let room = &self.rooms[key];
                self.room_codes.insert(code, key);
                client.room = Some(key);
                println!("room created at {code:?}, {key:?}");
                Some(ServerMessage::RoomCreated(room.info(&self.clients)))
            },
            ClientMessage::JoinRoom(code) => {
                let Some(room) = self.room_codes.get(&code).and_then(|key| self.rooms.get_mut(*key))
                else { return Some(ServerMessage::Error("Room not found".into())) };
                if room.players.contains(&client.key) { return Some(ServerMessage::Error("Already in that room".into())) }
                client.room = Some(room.key);
                room.players.push(client.key);

                let joiner = client.key;
                let info = room.info(&self.clients);
                update_room_pred(room, |k| k != joiner, &mut self.clients, &mut self.tx).await;
                Some(ServerMessage::RoomJoined(info))
            },
            ClientMessage::LeaveRoom => {
                let Some(room_key) = client.room else { return Some(ServerMessage::Error("Not in a room".into())) };
                let Some(room) = self.rooms.get_mut(room_key) else {return Some(ServerMessage::Error("Room doesn't exist".into())) };
                client.room = None;
                room.players.extract_if(.., |k| *k == client.key).for_each(drop);
                update_room_pred(room, |_| true, &mut self.clients, &mut self.tx).await;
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

async fn update_room_pred(room:&Room, pred:impl Fn(ClientKey)->bool, clients:&mut Clients, tx:&mut Sender<Message>) {
    let info = room.info(clients);
    for player in &room.players {
        if !(pred)(*player) { continue; }
            if clients[*player].send(&ServerMessage::RoomUpdate(info.clone())).await.is_err() {
                tx.send(Message::ConnectionLost(*player)).await.unwrap();
            }
        }
}

impl Room {
    fn info(&self, clients:&Clients) -> RoomInfo {
        RoomInfo {
            key: self.key, code: self.code,
            players: self.players.iter().copied().map(|key| {
                let client = &clients[key];
                PlayerInfo {
                    key, name: client.name.clone(),
                }
            }).collect()
        }
    }
}

impl Client {
    fn info(&self) -> PlayerInfo {
        PlayerInfo { key: self.key, name: self.name.clone() }
    }
}

fn new_room_code(room_codes: &mut RoomCodes) -> RoomCode {
    loop {
        let code = RoomCode(rand::random_range(0..=9999));
        if room_codes.get(&code).is_some() { continue; }
        break code;
    }
}

