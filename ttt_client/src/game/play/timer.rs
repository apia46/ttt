use std::time::Duration;

use macros::parse_color;
use serde::{Deserialize, Serialize};
use ttt_core::Player;
use vello::kurbo::Point;

use crate::{render::{Renderer, draw}, space::Space, util};

#[derive(Serialize, Deserialize)]
pub struct Timer {
    total: Duration,
    pub remaining_x: Duration,
    pub remaining_o: Duration,
}

impl Timer {
    pub fn new(time:Duration) -> Self {
        Timer {
            total: time, remaining_x: time, remaining_o: time,
        }
    }

    pub fn draw(&mut self, player:Player, renderer:&mut Renderer) {
        let time = match player { Player::X => self.remaining_x, Player::O => self.remaining_o };
        let text = if time.as_secs() < 60 { util::format_secs_millis(time) } else { util::format_mins_secs(time) };
        renderer.draw_text_immediate(Point::new(20., 50.).to_screen(), draw::BuildTextArgs {
            text: &text, font_size: 20., color: parse_color!("#ffffff"), center: (false, false)
        }, ());
    }

    // returns true on out of time
    pub fn process(&mut self, player:Player, delta_time:Duration) -> bool {
        let time = match player { Player::X => &mut self.remaining_x, Player::O => &mut self.remaining_o };
        if let Some(t) = time.checked_sub(delta_time) {
            *time = t; false
        } else { true }
    }
}

