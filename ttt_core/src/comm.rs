use serde::{Deserialize, Serialize};
use slotmap::new_key_type;

new_key_type! { pub struct ClientKey; }

// 0000-9999 for now
#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug)]
pub struct RoomCode(pub u32);

new_key_type! { pub struct RoomKey; }

new_key_type! { pub struct MatchKey; }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ClientMessage {
    WhoAmI,
    CreateRoom,
    JoinRoom(RoomCode),
    LeaveRoom,
    Error(String),
    // true for new/accept, false for cancel/decline
    Challenge(ClientKey, bool),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ServerMessage {
    YouAre(PlayerInfo),
    RoomCreated(RoomInfo),
    RoomJoinAttempted(Option<RoomInfo>),
    RoomUpdate(RoomInfo),
    LeftRoom,
    // true for new/accept, false for cancel/decline
    Challenged(ClientKey, bool),
    EnterMatch(MatchInfo),
    Error(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RoomInfo {
    pub key: RoomKey,
    pub code: RoomCode,
    pub players: Vec<PlayerInfo>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PlayerInfo {
    pub key: ClientKey,
    pub name: String,
    pub state: PlayerState
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum PlayerState { Ready, InGame }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MatchInfo {
    pub key: MatchKey,
    pub players: [ClientKey; 2],
}

