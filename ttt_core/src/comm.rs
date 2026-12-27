use serde::{Deserialize, Serialize};

// 0000-9999 for now
#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug)]
pub struct RoomCode(pub u32);

#[derive(Serialize, Deserialize)]
pub enum ClientMessage {
    NewRoom,
    JoinRoom(RoomCode),
    Error(String),
}

#[derive(Serialize, Deserialize)]
pub enum ServerMessage {
    RoomCreated(RoomCode),
    Error(String),
}


