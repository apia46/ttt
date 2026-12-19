use serde::{Deserialize, Serialize};
use ttt_core::Position;

use crate::{board::position::PositionExtend, game::{PlayState, play::{PlayStateState, domain::Domain}}};

#[derive(Serialize, Deserialize)]
pub struct Undo {
    position: Position,
    domain: Domain,
    state: Box<PlayStateState>,
}

impl Undo {
    pub fn new(position:Position, previous_domain:Domain, previous_state:PlayStateState) -> Self {
        Undo { position, domain: previous_domain, state: Box::new(previous_state) }
    }

    pub fn apply(self, play_state: &mut PlayState) {
        let Undo { position, domain, state } = self;
        play_state.domain = domain;
        play_state.state = *state;
        let layer = position.get_layer_mut(&mut play_state.board.board, false);
        layer.value = ttt_core::Value::Empty;
        let mut pos_curr = position.out_one().unwrap();
        loop {
            pos_curr.get_layer_mut(&mut play_state.board.board, false).update_value_from_content();
            pos_curr = if let Some(p) = pos_curr.out_one() { p } else { break };
        }
    }
}

