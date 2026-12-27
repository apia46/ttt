use std::{collections::HashSet};

use educe::Educe;
use vello::kurbo::{Point, Vec2};
use winit::{event::{ElementState, KeyEvent, MouseButton}, keyboard::{KeyCode, PhysicalKey}};

use ttt_core::Position;

use crate::{space::Screen, window::Window};
use crate::state::State;

pub struct MouseInput {
    pub state: ElementState,
    pub button: MouseButton,
    pub consumed: bool,
}

impl MouseInput {
    pub fn new(state:ElementState, button:MouseButton) -> Self {
        MouseInput { state, button, consumed: false }
    }

    #[must_use]
    pub fn consume_lclick(&mut self) -> bool {
        let is = matches!(self, MouseInput { state: ElementState::Released, button: MouseButton::Left, consumed: false });
        if is { self.consumed = true; }
        is
    }
}


#[derive(Educe)]
#[educe(Default)]
pub struct InputState {
    pub mouse_position: Screen<Point>,
    pub mouse_board_position: Option<Position>,
    pub camera_drag: bool,
    pub held_keys: HashSet<KeyCode>,
}

pub fn mouse_moved(to:Screen<Point>, state:&mut State, window:&Window) {
    let from = state.input_state.mouse_position;
    let distance = to.to_vec2() - from.to_vec2();
    state.input_state.mouse_position = to;
    if state.input_state.camera_drag { state.camera.drag_input(distance); }
    state.game_state.mouse_moved(&mut state.input_state, window, &state.camera);
}

pub fn mouse_input(mut input:MouseInput, state:&mut State, window:&Window) {
    state.game_state.mouse_input(&mut state.input_state,  &mut state.async_state, &mut input, window, &mut state.camera);
    match input.button {
        MouseButton::Right | MouseButton::Middle => state.input_state.camera_drag = input.state == ElementState::Pressed,
        _ => {}
    }
}

pub fn mouse_scroll(amount:Vec2, state:&mut State) {
    state.camera.scroll_input(amount.y, state.input_state.mouse_position);
}

pub fn keyboard_input(event:KeyEvent, state:&mut State, window:&Window) {
    let KeyEvent { physical_key:PhysicalKey::Code(key), state:key_state, .. } = event else { return; };
    let held_keys = &mut state.input_state.held_keys;
    match key_state {
        ElementState::Pressed => {
            held_keys.insert(key);
            match key {
                KeyCode::KeyH => {
                    state.camera.home(&window);
                },
                _ => {}
            }
        },
        ElementState::Released => {
            held_keys.remove(&key);
        }
    }
}

impl InputState {
    #[must_use]
    pub fn keyboard_input_direction(&self) -> Vec2 {
        let mut result = Vec2::ZERO;
        for (key, direction) in [
            (KeyCode::KeyW, Vec2::new(0., -1.)), (KeyCode::KeyA, Vec2::new(-1., 0.)),
            (KeyCode::KeyS, Vec2::new(0., 1.)), (KeyCode::KeyD, Vec2::new(1., 0.)),
        ] {
            result += self.held_keys.get(&key).and(Some(direction)).unwrap_or_default();
        }
        result
    }
}

