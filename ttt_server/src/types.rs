use std::{collections::{HashMap, HashSet}, net::SocketAddr};

use futures_util::{SinkExt, stream::{SplitSink, SplitStream}};
use slotmap::SlotMap;
use tokio::{net::TcpStream, sync::mpsc::Sender};
use tokio_tungstenite::{WebSocketStream, tungstenite::{self}};
use ttt_core::comm::{AccountKey, ClientKey, MatchInfo, MatchKey, PlayerInfo, RoomCode, RoomInfo, RoomKey, ServerMessageRef};
use uuid::Uuid;

use crate::Message;

pub type Source = SplitStream<WebSocketStream<TcpStream>>;

pub type Accounts = SlotMap<AccountKey, Account>;
pub type Clients = SlotMap<ClientKey, Client>;
pub type Rooms = SlotMap<RoomKey, Room>;
pub type Matches = SlotMap<MatchKey, Match>;
pub type RoomCodes = HashMap<RoomCode, RoomKey>;

pub struct Connection {
    pub ws: WebSocketStream<TcpStream>,
    pub addr: SocketAddr,
}

#[derive(Debug)]
pub struct Client {
    pub key: ClientKey,
    pub account: AccountKey, // should always be valid
    pub addr: SocketAddr,
    pub sink: SplitSink<WebSocketStream<TcpStream>, tungstenite::Message>,
}

#[derive(Debug, Clone)]
pub struct Account {
    pub key: AccountKey, // everyone can have this
    pub reconnect_id: Uuid, // only that account can have this
    pub name: String,
    pub room: Option<RoomKey>,
    pub current_match: Option<MatchKey>,
}

#[derive(Debug)]
pub struct Room {
    pub key: RoomKey,
    pub code: RoomCode,
    pub players: Vec<ClientKey>,
    pub challenges: HashSet<(ClientKey, ClientKey)>, // (a,b): a challenging b
}

#[derive(Debug)]
pub struct Match {
    pub key: MatchKey,
    pub players: [AccountKey; 2],
}

impl Client {
    pub async fn send(&mut self, message:ServerMessageRef<'_>, tx:&mut Sender<Message>) {
        let bytes = (postcard::to_stdvec(&message).unwrap()).into();
        if self.sink.send(tungstenite::Message::Binary(bytes)).await.is_err() {
            tx.send(Message::ConnectionLost(self.key)).await.unwrap();
        }
    }

    pub fn info(&self, account:&Account) -> PlayerInfo {
        PlayerInfo {
            key: self.key,
            account: account.key,
            name: account.name.clone(),
            current_match: account.current_match,
        }
    }
}

impl Account {
    pub fn new(key:AccountKey, name:String, reconnect_id:Uuid) -> Self {
        Account {
            key, name,
            reconnect_id,
            room: None,
            current_match: None,
        }
    }
}

impl Room {
    /// panics if some clients arent connected
    pub fn info(&self, clients:&Clients, accounts:&Accounts) -> RoomInfo {
        RoomInfo {
            key: self.key, code: self.code,
            players: self.players.iter().copied().map(|key| {
                let client = &clients[key];
                let account = &accounts[client.account];
                client.info(account)
            }).collect()
        }
    }
}


impl Match {
    pub fn info(&self) -> MatchInfo {
        MatchInfo { key: self.key, players: self.players }
    }
}

