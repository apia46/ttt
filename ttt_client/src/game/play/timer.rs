use std::time::Duration;

use serde::{Deserialize, Serialize};
use ttt_core::Player;

use crate::util;

#[derive(Serialize, Deserialize, Clone)]
pub struct Timer {
    total: Duration,
    remaining_x: Duration,
    remaining_o: Duration,
}

impl Timer {
    pub fn new(time:Duration) -> Self {
        Timer {
            total: time, remaining_x: time, remaining_o: time,
        }
    }

    // returns true on out of time
    pub fn process(&mut self, player:Player, delta_time:Duration) -> bool {
        let time = match player { Player::X => &mut self.remaining_x, Player::O => &mut self.remaining_o };
        if let Some(t) = time.checked_sub(delta_time) {
            *time = t; false
        } else { true }
    }

    pub fn remaining(&self, player:Player) -> Duration {
        match player { Player::X => self.remaining_x, Player::O => self.remaining_o }
    }

    pub fn remaining_str(&self, player:Player) -> String {
        let time = self.remaining(player);
        if time.as_secs() < 60 { util::format_secs_millis(time) } else { util::format_mins_secs(time) }
    }

    pub fn remaining_fract(&self, player:Player) -> f64 {
        self.remaining(player).as_secs_f64() / self.total.as_secs_f64()
    }
}

