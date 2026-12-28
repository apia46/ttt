use serde::{Deserialize, Serialize};
use slotmap::new_key_type;

new_key_type! { pub struct ClientKey; }

// 0000-9999 for now
#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug)]
pub struct RoomCode(pub u32);

new_key_type! { pub struct RoomKey; }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ClientMessage {
    WhoAmI,
    CreateRoom,
    JoinRoom(RoomCode),
    LeaveRoom,
    Error(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ServerMessage {
    YouAre(PlayerInfo),
    RoomCreated(RoomInfo),
    RoomJoinAttempted(Option<RoomInfo>),
    RoomUpdate(RoomInfo),
    LeftRoom,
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
}

