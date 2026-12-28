use std::{sync::Arc, time::{Duration, Instant}};

use rustls::{ClientConfig, RootCertStore};
use tokio::runtime::Runtime;
use winit::event_loop::EventLoopProxy;

use crate::{app::OtherEvent, game::GameState, input::{self, InputState}, render::{RenderState, Renderer}, space::Camera, window::Window};

pub struct State {
    pub start_time: Instant,
    pub input_state: InputState,
    pub render_state: RenderState,
    pub async_state: AsyncState,
    pub camera: Camera,
    pub game_state: GameState,
}

impl State {
    pub fn new(proxy:EventLoopProxy<OtherEvent>) -> Self {
        State {
            start_time: Instant::now(),
            input_state: Default::default(),
            render_state: Default::default(),
            async_state: AsyncState { 
                runtime: Arc::new(Runtime::new().unwrap()),
                event_loop_proxy: proxy,
                // why is this so much config
                rustls_config: Arc::new(
                    ClientConfig::builder_with_provider(
                        Arc::new(
                        #[allow(deprecated, reason = "couldnt get the aws one to compile. might try again later")]
                            rustls::crypto::ring::default_provider()
                        )
                    ).with_safe_default_protocol_versions().unwrap()
                    .with_root_certificates(RootCertStore {
                        roots: webpki_roots::TLS_SERVER_ROOTS.into()
                    }).with_no_client_auth()
                ),
            },
            camera: Default::default(),
            game_state: Default::default(),
        }
    }

    pub fn process(&mut self, _renderer:&mut Renderer, delta_time:Duration, window:&Window) {
        self.camera.process(&self.input_state, delta_time.as_secs_f64());
        if self.camera.camera_moved {
            input::mouse_moved(self.input_state.mouse_position, self, window);
        }
        self.game_state.process(&mut self.async_state, delta_time);
    }
}

// TODO: the organisation of states in this is getting a bit messy
pub struct AsyncState {
    pub runtime: Arc<Runtime>,
    pub event_loop_proxy: EventLoopProxy<OtherEvent>,
    pub rustls_config: Arc<ClientConfig>,
}

