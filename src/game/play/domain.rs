use serde::{Deserialize, Serialize};

use crate::{board::Position, game::Player};

#[derive(Serialize, Deserialize)]
pub enum Domain {
    Shared(Position),
    Seperate(Position, Position),
}

impl Domain {
    pub fn current(&self, player:Player) -> &Position {
        match self {
            Domain::Shared(position) => position,
            Domain::Seperate(x, o) => match player {
                Player::X => x,
                Player::O => o,
            }
        }
    }

    pub fn current_mut(&mut self, player:Player) -> &mut Position {
        match self {
            Domain::Shared(position) => position,
            Domain::Seperate(x, o) => match player {
                Player::X => x,
                Player::O => o,
            }
        }
    }
}

