use enum_ref::EnumRef;
use serde::{Deserialize, Serialize};
use slotmap::new_key_type;
use uuid::Uuid;

new_key_type! { pub struct ClientKey; }

new_key_type! { pub struct AccountKey; }

// 0000-9999 for now
#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug)]
pub struct RoomCode(pub u32);

new_key_type! { pub struct RoomKey; }

new_key_type! { pub struct MatchKey; }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ClientHello {
    CreateAccount,
    Reconnect(AccountKey, Uuid),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ServerHello {
    AccountCreated(PlayerInfo, Uuid),
    ReconnectAttempted(Option<(PlayerInfo, Uuid)>),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ClientMessage {
    CreateRoom,
    JoinRoom(RoomCode),
    LeaveRoom,
    Error(String),
    // true for new/accept, false for cancel/decline
    Challenge(ClientKey, bool),
}

#[derive(EnumRef)]
#[derive(Serialize, Deserialize, Clone, Debug)]
#[enum_ref(Serialize)]
pub enum ServerMessage {
    RoomCreated(RoomInfo),
    RoomJoinAttempted(Option<RoomInfo>),
    RoomUpdate(RoomInfo),
    LeftRoom,
    Challenged(ClientKey, bool),
    ChallengedBy(ClientKey, bool),
    EnterMatch(MatchInfo),
    Error(String),
}

pub type ServerMessageRef<'a> = <ServerMessage as EnumRef>::Ref<'a>;

pub trait SendClient: Serialize {}
impl SendClient for ServerHello {}
impl SendClient for &ServerMessage {}
impl SendClient for ServerMessageRef<'_> {}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RoomInfo {
    pub key: RoomKey,
    pub code: RoomCode,
    pub players: Vec<PlayerInfo>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PlayerInfo {
    pub account: AccountKey,
    pub key: ClientKey,
    pub name: String,
    pub current_match: Option<MatchKey>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub enum PlayerState { Ready, InGame }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MatchInfo {
    pub key: MatchKey,
    pub players: [AccountKey; 2],
}

impl ServerHello {
    pub fn player_info(&self) -> Option<&PlayerInfo> {
        match self {
            ServerHello::AccountCreated(info, _) => Some(info),
            ServerHello::ReconnectAttempted(info) => info.as_ref().map(|x| &x.0),
        }
    }
}

