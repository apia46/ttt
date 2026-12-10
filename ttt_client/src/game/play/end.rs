use serde::{Deserialize, Serialize};
use vello::kurbo::{Point, Size};

use ttt_core::Player;
use crate::{game::STYLE, input::{InputState, MouseInput}, render::{Renderer, draw}, space::{Camera, Space, World, anchor::{ScreenAnchor, ScreenAnchorContext, BottomMiddle}}, ui::{button::simple::{NewSimpleButtonArgs, SimpleButton}, Interact, Draw}, window::Window};

#[derive(Serialize, Deserialize)]
pub struct EndState {
    winner: Option<Player>,
    #[serde(skip)] #[serde(default="restart_button")]
    restart_button: SimpleButton<'static, ScreenAnchorContext<BottomMiddle>>,
}

fn restart_button() -> SimpleButton<'static, ScreenAnchorContext<BottomMiddle>> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: ScreenAnchor::from_center_size(Point::new(0., -50.).wrapped(), Size::new(100., 50.).wrapped()),
        text: "Restart", style: STYLE.into(), disabled: false,
    })
}

impl EndState {
    pub fn new(winner:Option<Player>) -> Self {
        EndState { winner, restart_button: restart_button() }
    }

    pub fn draw(&mut self, renderer:&mut Renderer, camera:&Camera, window:&Window) {
        let text = match self.winner {
            None => "Tie!",
            Some(Player::X) => "Player X win!",
            Some(Player::O) => "Player O win!",
        };
        renderer.draw_text_immediate(World::<Point>::new(0., -470.), draw::BuildTextArgs {
            text, font_size: 70., color: crate::game::play::color(self.winner), center: (true, true)
        }, &camera);
        self.restart_button.draw(renderer, window);
    }

    pub fn mouse_moved(&mut self, input_state:&InputState, window:&Window) {
        self.restart_button.mouse_moved(input_state, window);
    }

    /// returns true if the game restarted
    pub fn mouse_input(&mut self, input:&mut MouseInput) -> bool {
        self.restart_button.mouse_input(input)
    }
}

