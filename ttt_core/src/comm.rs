use serde::{Deserialize, Serialize};
use slotmap::new_key_type;

// 0000-9999 for now
#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug)]
pub struct RoomCode(pub u32);

new_key_type! { pub struct RoomKey; }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ClientMessage {
    NewRoom,
    JoinRoom(RoomCode),
    LeaveRoom,
    Error(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ServerMessage {
    RoomCreated(RoomInfo),
    RoomJoined(RoomInfo),
    LeftRoom,
    Error(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RoomInfo {
    pub key: RoomKey,
    pub code: RoomCode,
}

