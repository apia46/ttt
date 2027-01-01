use std::sync::{Arc, Mutex};

use tokio::sync::mpsc;
use ttt_core::{Player, Timer};

pub async fn timekeeper(rx:mpsc::Receiver<()>, timer:Arc<Mutex<Timer>>) -> Player {
    todo!()
}

