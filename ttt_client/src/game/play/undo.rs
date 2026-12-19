use serde::{Deserialize, Serialize};
use ttt_core::Position;

use crate::{board::position::PositionExtend, game::{PlayState, play::{PlayStateState, domain::Domain}}};

#[derive(Serialize, Deserialize, Default)]
pub struct UndoState {
    pub undo_stack: Vec<Undo>,
}

#[derive(Serialize, Deserialize)]
pub struct Undo {
    position: Position,
    domain: Domain,
    state: Box<PlayStateState>,
}

impl UndoState {
    pub fn turn_passed(&mut self, position:Position, previous_domain:Domain, previous_state:PlayStateState) {
        self.undo_stack.push(Undo { position, domain: previous_domain, state: Box::new(previous_state) });
    }
}

impl Undo {
    pub fn apply(self, play_state: &mut PlayState) {
        let Undo { position, domain, state } = self;
        play_state.domain = domain;
        play_state.state = *state;
        play_state.turn = play_state.turn.other();
        let layer = position.get_layer_mut(&mut play_state.board.board, false);
        layer.value = ttt_core::Value::Empty;
        let mut pos_curr = position.out_one().unwrap();
        loop {
            let layer = pos_curr.get_layer_mut(&mut play_state.board.board, false);
            if let Some(new_value) = layer.update_value_from_content() && !new_value.is_full() {
                layer.expand_or_create();
            }
            pos_curr = if let Some(p) = pos_curr.out_one() { p } else { break };
        }
    }
}

