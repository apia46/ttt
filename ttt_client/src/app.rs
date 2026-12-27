use std::time::{Duration, Instant};

use replace_with::replace_with_or_abort;
use ttt_core::comm::ServerMessage;
use vello::kurbo::Vec2;
use winit::{application::ApplicationHandler, error::EventLoopError, event::{MouseScrollDelta, WindowEvent}, event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy}, window::WindowId};

use crate::{Game, input::MouseInput};
use crate::input;

pub struct App {
    event_loop: EventLoop<OtherEvent>,
    app_handler: AppHandler,
}

impl App {
    #[must_use]
    pub fn new() -> Self {
        let event_loop = EventLoop::with_user_event().build().unwrap();
        let app_handler = AppHandler::Starting(event_loop.create_proxy());
        App { event_loop, app_handler }
    }

    #[must_use]
    pub fn run(mut self) -> Result<(), EventLoopError> {
        self.event_loop.run_app(&mut self.app_handler)
    }
}

enum AppHandler {
    Starting(EventLoopProxy<OtherEvent>), // keep this to give to the AsyncState when its created
    Running(Game),
}

#[derive(Debug, Default)]
pub enum OtherEvent {
    ConnectionClosed,
    ServerMessage(ServerMessage),
    #[default] Consumed
}

impl ApplicationHandler<OtherEvent> for AppHandler {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);
        replace_with_or_abort(self, |s| {
            let AppHandler::Starting(proxy) = s else { panic!() };
            let mut game = pollster::block_on(Game::new(event_loop, proxy));
            game.state.camera.go_to_default_pos(&game.window);
            AppHandler::Running(game)
        });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        match (event, self) {
            (WindowEvent::Focused(true), AppHandler::Running(game)) if let Some(refresh_rate) = game.window.get_refresh_rate() => {
                // i cant figure out a better place to put this
                game.state.render_state.refresh_rate = refresh_rate;
            },
            (WindowEvent::CloseRequested, _) => event_loop.exit(),
            (WindowEvent::Resized(size), AppHandler::Running(game)) => {
                game.window.resize(size);
            },
            (WindowEvent::ScaleFactorChanged { scale_factor, inner_size_writer:_ }, AppHandler::Running(game)) => {
                game.window.update_scale_factor(scale_factor);
            },
            (WindowEvent::KeyboardInput { device_id:_ , event, is_synthetic:_ }, AppHandler::Running(game)) => {
                input::keyboard_input(event, &mut game.state, &game.window);
            },
            (WindowEvent::CursorMoved { device_id:_, position }, AppHandler::Running(game)) => {
                input::mouse_moved(game.window.point_to_screen(position), &mut game.state, &game.window);
            },
            (WindowEvent::MouseWheel { device_id:_, delta, phase:_ }, AppHandler::Running(game)) => {
                input::mouse_scroll(match delta {
                    MouseScrollDelta::LineDelta(x, y) => Vec2::new(x as f64, y as f64) * 16.,
                    MouseScrollDelta::PixelDelta(position) => Vec2::new(position.x, position.y),
                }, &mut game.state);
            },
            (WindowEvent::MouseInput { device_id:_, state, button }, AppHandler::Running(game)) => {
                input::mouse_input(MouseInput::new(state, button), &mut game.state, &game.window);
            },
            (WindowEvent::RedrawRequested, AppHandler::Running(game)) => {
                game.window.render(|w| game.renderer.draw_scene(&game.state.render_state, &game.state.input_state, &mut game.state.game_state, &game.state.camera, w));
            },
            _ => {},
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, mut event:OtherEvent) {
        let AppHandler::Running(game) = self else { return; };
        game.state.game_state.other_event(&mut event);
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        let AppHandler::Running(game) = self else { return; };

        let render_state = &mut game.state.render_state;
        if let Some(delta_time) = tick(&game.state.start_time, &mut render_state.previous_frame, &render_state.refresh_rate) {
            game.state.render_state.delta_time = delta_time.as_secs_f64();
            game.state.process(&mut game.renderer, delta_time, &game.window);
            game.window.request_redraw();
        }
    }
}

#[must_use]
pub fn tick(start:&Instant, previous:&mut Duration, length:&Duration) -> Option<Duration> {
    let current = start.elapsed();
    let delta_time = current - *previous;
    if delta_time >= *length {
        *previous = current;
        Some(delta_time)
    } else { None }
}

