use serde::{Deserialize, Serialize};
use ttt_core::Position;

use crate::{board::position::PositionExtend, game::{PlayState, play::{ExpandPrompt, PlayStateState, domain::Domain, timer::Timer}}, space::Camera, window::Window};

#[derive(Serialize, Deserialize, Default)]
pub struct UndoState {
    pub undo_stack: Vec<Undo>,
}

#[derive(Serialize, Deserialize)]
pub enum Undo {
    Move(Move),
    Expand(Domain, ExpandPrompt),
}

#[derive(Serialize, Deserialize)]
pub struct Move {
    position: Position,
    domain: Domain,
    state: Box<PlayStateState>,
    timer: Option<Timer>,
}

impl UndoState {
    pub fn turn_passed(&mut self, position:Position, previous_domain:Domain, previous_state:PlayStateState, timer:Option<Timer>) {
        self.undo_stack.push(Undo::Move(Move { position, domain: previous_domain, state: Box::new(previous_state), timer }));
    }

    pub fn expanded(&mut self, previous_domain:Domain, prompt:ExpandPrompt) {
        self.undo_stack.push(Undo::Expand(previous_domain, prompt));
    }
}

impl Undo {
    pub fn apply(self, play_state: &mut PlayState, camera:&mut Camera, window:&Window) {
        match self {
            Self::Move(Move { position, domain, state, timer }) => {
                play_state.domain = domain;
                play_state.state = *state;
                play_state.turn = play_state.turn.other();
                play_state.timer = timer;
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
            },
            Self::Expand(domain, prompt) => {
                play_state.board.unexpand();
                play_state.state = PlayStateState::ExpandPrompt(prompt);
                play_state.domain = domain;
                camera.untriple(window);
            }
        }
    }
}

