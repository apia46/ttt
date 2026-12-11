use std::path::PathBuf;

use educe::Educe;
use macros::parse_color;

use crate::{game::start_dialog::Outcome, input::{InputState, MouseInput}, render::Renderer, save::{self, SaveState}, space::{Camera, anchor::{ScreenAnchorContext, TopLeft}}, ui::{self, Draw, Interact}, window::Window};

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
};

#[derive(Educe)]
#[educe(Default)]
pub enum GameState {
    #[educe(Default)] Start(StartDialog<ScreenAnchorContext<TopLeft>>),
    Play(PlayState, SaveState),
}

impl GameState {
    pub fn start_game(&mut self, fixed_size:Option<usize>, seperate_domains:bool) {
        *self = GameState::Play(PlayState::new(fixed_size, seperate_domains), SaveState::new());
    }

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

    pub fn mouse_input(&mut self, input_state:&InputState, input:&mut MouseInput, window:&Window, camera:&mut Camera) {
        match self {
            GameState::Start(start_state) => {
                match start_state.mouse_input(input) {
                    Some(Outcome::New) => {
                        let fixed_size = start_state.fixed_size();
                        let seperate_domains = start_state.seperate_domains();
                        self.start_game(fixed_size, seperate_domains);
                    },
                    Some(Outcome::LoadFromFile) => {
                        match save::load(PathBuf::default()) {
                            Ok((play_state, save_state)) => { *self = GameState::Play(play_state, save_state); },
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

    pub fn process(&mut self) {
        match self {
            GameState::Start(_) => {},
            GameState::Play(play_state, save_state) => {
                save_state.process(play_state);
            }
        }
    }
}

