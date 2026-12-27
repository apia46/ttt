use serde::{Deserialize, Serialize};
use num_enum::TryFromPrimitive;

mod position;
pub use position::{Position, PositionSpecificity};

pub mod comm;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Value {
    X, O, Tie, Some, #[default] Empty,
}

impl Value {
    #[must_use]
    pub fn is_full(self) -> bool {
        match self {
            Value::X | Value::O | Value::Tie => true,
            _ => false,
        }
    }
}

#[derive(Clone, Copy, TryFromPrimitive, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Direction {
    TL, TM, TR,
    ML, MM, MR,
    BL, BM, BR,
}

impl Direction {
    #[must_use]
    pub fn next(self) -> Option<Direction> {
        (self as u8 + 1).try_into().ok()
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Player { X, O }
impl Player {
    #[must_use]
    pub fn to_value(self) -> Value {
        match self {
            Player::X => Value::X,
            Player::O => Value::O,
        }
    }

    #[must_use]
    pub fn other(self) -> Player {
        match self {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }
}

impl From<Value> for Option<Option<Player>> {
    fn from(value: Value) -> Self {
        match value {
            Value::X => Some(Some(Player::X)),
            Value::O => Some(Some(Player::O)),
            Value::Tie => Some(None),
            _ => None,
        }
    }
}
