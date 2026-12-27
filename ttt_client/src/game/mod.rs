use std::time::Duration;

use educe::Educe;
use macros::parse_color;

use crate::{app::OtherEvent, game::start_dialog::Outcome, input::{InputState, MouseInput}, render::Renderer, save::{self, SaveState}, space::{Camera, anchor::{ScreenAnchorContext, TopLeft}}, state::AsyncState, ui::{self, Draw, Interact}, window::Window};

mod start_dialog;
mod play;

use start_dialog::StartDialog;
pub use play::PlayState;

const STYLE:ui::Style = ui::Style {
    fill_color: parse_color!("#223344"),
    hover_fill_color: parse_color!("#476685"),
    border_color: parse_color!("#668899"),
    text_color: parse_color!("#ffffff"),
    slider_back_color: parse_color!("#1a1833"),
    accent_confirm_color: parse_color!("#66997a"),
    accent_decline_color: parse_color!("#854747"),
    font_size: 20.,
    button_font_size: 16.,
    small_font_size: 14.,
};

#[derive(Educe)]
#[educe(Default)]
pub enum GameState {
    #[educe(Default)] Start(StartDialog<ScreenAnchorContext<TopLeft>>),
    Play(PlayState, SaveState),
}

impl GameState {
    fn restart(&mut self) {
        *self = GameState::default();
    }

    pub fn draw(&mut self, renderer:&mut Renderer, input_state:&InputState, window:&Window, camera:&Camera) {
        match self {
            GameState::Start(start_state) => {
                start_state.draw(renderer, window);
            },
            GameState::Play(play_state, _) => {
                play_state.draw(renderer, input_state, window, camera);
            },
        }
    }

    pub fn mouse_moved(&mut self, input_state:&mut InputState, window:&Window, camera:&Camera) {
        match self {
            GameState::Start(start_state) => {
                start_state.mouse_moved(input_state, window);
            },
            GameState::Play(play_state, _) => {
                play_state.mouse_moved(input_state, window, camera);
            },
        }
    }

    pub fn mouse_input(&mut self, input_state:&InputState, async_state:&mut AsyncState, input:&mut MouseInput, window:&Window, camera:&mut Camera) {
        match self {
            GameState::Start(start_state) => {
                match start_state.mouse_input(input, async_state) {
                    Some(Outcome::New) => {
                        *self = GameState::Play(PlayState::new(start_state), SaveState::new());
                    },
                    Some(Outcome::LoadFromFile(file)) => {
                        match save::load(file.into()) {
                            Ok((mut play_state, save_state)) => {
                                play_state.update();
                                *self = GameState::Play(play_state, save_state);
                            },
                            Err(e) => { println!("{e:?}"); }
                        }
                    },
                    None => {}
                }
            },
            GameState::Play(play_state, save_state) => {
                if let Some(outcome) = play_state.mouse_input(input_state, input, window, camera) {
                    match outcome {
                        play::Outcome::Save => {
                            if let Err(e) = save_state.save(play_state) { println!("{e:?}"); }
                        },
                        play::Outcome::GameEnd => { self.restart(); },
                        play::Outcome::SaveAndExit => {
                            if let Err(e) = save_state.save(play_state) { println!("{e:?}"); }
                            else { self.restart(); }
                        }
                    }
                }
            }
        }
    }

    pub fn process(&mut self, async_state:&mut AsyncState, delta_time:Duration) {
        match self {
            GameState::Start(start_dialog) => {
                start_dialog.process(async_state);
            },
            GameState::Play(play_state, save_state) => {
                play_state.process(delta_time);
                save_state.process(play_state);
            }
        }
    }

    pub fn other_event(&mut self, event:&mut OtherEvent) {
        match self {
            GameState::Start(start_dialog) => {
                start_dialog.other_event(event);
            },
            GameState::Play(play_state, save_state) => {
                
            }
        }
    }
}

