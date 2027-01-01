use std::time::Duration;

use serde::{Deserialize, Serialize};
use num_enum::TryFromPrimitive;

mod position;
pub use position::{Position, PositionSpecificity};

pub mod board;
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

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Timer {
    total: Duration,
    remaining_x: Duration,
    remaining_o: Duration,
}

impl Timer {
    pub fn new(time:Duration) -> Self {
        Timer {
            total: time, remaining_x: time, remaining_o: time,
        }
    }

    // returns true on out of time
    pub fn process(&mut self, player:Player, delta_time:Duration) -> bool {
        let time = match player { Player::X => &mut self.remaining_x, Player::O => &mut self.remaining_o };
        if let Some(t) = time.checked_sub(delta_time) {
            *time = t; false
        } else { true }
    }

    pub fn remaining(&self, player:Player) -> Duration {
        match player { Player::X => self.remaining_x, Player::O => self.remaining_o }
    }

    pub fn remaining_fract(&self, player:Player) -> f64 {
        self.remaining(player).as_secs_f64() / self.total.as_secs_f64()
    }
}

