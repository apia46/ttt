use std::{collections::HashMap, net::SocketAddr, ops::Deref, sync::{Arc, Mutex, MutexGuard}};

use futures_util::{SinkExt, stream::{SplitSink, SplitStream}};
use serde::Serialize;
use slotmap::SlotMap;
use tokio::{net::TcpStream, sync::mpsc::{self, Sender}, task::{JoinHandle, JoinSet}};
use tokio_tungstenite::{WebSocketStream, tungstenite::{self}};
use ttt_core::{Player, Timer, comm::{ClientKey, MatchCode, MatchInfo, MatchKey, MatchSettings, ServerHello, ServerMessage}};

use crate::Message;

pub type Source = SplitStream<WebSocketStream<TcpStream>>;

pub type Clients = SlotMap<ClientKey, Client>;
pub type Matches = SlotMap<MatchKey, Match>;
pub type MatchCodes = HashMap<MatchCode, MatchKey>;

pub struct Connection {
    pub ws: WebSocketStream<TcpStream>,
    pub addr: SocketAddr,
}

#[derive(Debug)]
pub struct Client {
    pub key: ClientKey,
    pub addr: SocketAddr,
    pub sink: SplitSink<WebSocketStream<TcpStream>, tungstenite::Message>,
    pub current_match: MatchKey,
    pub current_role: Option<Player>,
}

#[derive(Debug)]
pub struct Match {
    pub key: MatchKey,
    pub code: MatchCode,
    pub player_x: Option<ClientKey>,
    pub player_o: Option<ClientKey>,
    pub host: Player,
    pub watchers: Vec<ClientKey>,
    pub state: MatchState,
    pub settings: MatchSettings,
}

#[derive(Debug)]
pub enum MatchState {
    NotStarted,
    Started(Option<TimerState>),
}

#[derive(Debug)]
pub struct TimerState {
    pub timer: Arc<Mutex<Timer>>,
    pub timekeeper: JoinSet<Player>,
    pub tx: mpsc::Sender<()>,
}

pub type KillTask = fn(JoinHandle<Player>);

pub trait SendClient : Serialize {}
impl SendClient for ServerHello {}
impl SendClient for ServerMessage {}

impl Client {
    pub async fn send(&mut self, message:impl SendClient, tx:&mut Sender<Message>) {
        let bytes = (postcard::to_stdvec(&message).unwrap()).into();
        if self.sink.send(tungstenite::Message::Binary(bytes)).await.is_err() {
            tx.send(Message::ConnectionLost(self.key)).await.unwrap();
        }
    }
}

impl Match {
    pub fn info(&self) -> MatchInfo {
        MatchInfo {
            code: self.code,
            player_x: self.player_x.is_some(),
            player_o: self.player_o.is_some(),
            started: matches!(self.state, MatchState::Started(..)),
            timer: self.state.timer().as_ref().map(|t| t.deref().clone()),
            settings: self.settings.clone(),
        }
    }

    pub fn player(&mut self, player:Player) -> &mut Option<ClientKey> {
        match player {
            Player::X => &mut self.player_x,
            Player::O => &mut self.player_o,
        }
    }
}

impl MatchState {
    fn timer(&self) -> Option<MutexGuard<Timer>> {
        let MatchState::Started(Some(t)) = self else { return None };
        Some(t.timer.lock().unwrap())
    }
}

