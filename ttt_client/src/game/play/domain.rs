use serde::{Deserialize, Serialize};

use ttt_core::{Direction, Player, Position};

#[derive(Serialize, Deserialize, Clone)]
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

    // returns the previous domain
    pub fn expand(&mut self) -> Domain {
        match self {
            Domain::Shared(position) => {
                let position = position.prepend(Direction::MM);
                std::mem::replace(self, Domain::Shared(position))
            },
            Domain::Seperate(x, o) => {
                let x = x.prepend(Direction::MM);
                let o = o.prepend(Direction::MM);
                std::mem::replace(self, Domain::Seperate(x, o))
            }
        }
    }
}

