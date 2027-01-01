use std::time::Duration;

use enum_ref::EnumRef;
use serde::{Deserialize, Serialize};
use slotmap::new_key_type;

use crate::{Player, Position, Timer, board::Board};

new_key_type! { pub struct ClientKey; }

// 0000-9999 for now
#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug)]
pub struct MatchCode(pub u32);

new_key_type! { pub struct MatchKey; }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ClientHello {
    CreateMatch(MatchSettings),
    JoinMatch(MatchCode),
    WatchMatch(MatchCode),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ServerHello {
    CreateMatch(MatchInfo),
    JoinMatch(Result<MatchInfo, JoinMatchError>),
    WatchMatch(Option<MatchInfo>),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum JoinMatchError {
    WrongCode, MatchFull
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ClientMessage {
    Error(String),
    StartMatch,
    Move(Position),
    RequestBoard,
    Board(Board),
}

#[derive(Serialize, Deserialize, Clone, Debug, EnumRef)]
#[enum_ref(Serialize)]
pub enum ServerMessage {
    Error(String),
    StartMatch,
    Move(Player, Position, Duration),
    RequestBoard,
    Board(Board),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MatchInfo {
    pub code: MatchCode,
    pub player_x: bool,
    pub player_o: bool,
    pub started: bool,
    pub timer: Option<Timer>,
    pub settings: MatchSettings,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MatchSettings {
    pub fixed_board_size: Option<usize>,
    pub timer: Option<Duration>,
    pub role: HostRole,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub enum HostRole {
    Fixed(Player), Random,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Move {
    pub player: Player,
    pub position: Position,
    pub timer: Option<Timer>,
}

