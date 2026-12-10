use macros::parse_color;
use parley::{FontContext, LayoutContext};
use vello::{Scene, peniko::{Color, Gradient, ImageBrush, ImageData}};

pub const BG_COLOR:Color = parse_color!("#161e4e");

use crate::{game::GameState , space::Camera , window::Window};
use crate::input::InputState;

mod state;
pub mod draw;

pub use state::RenderState;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorBrush(Color);

impl Default for ColorBrush {
    fn default() -> Self {
        ColorBrush(Color::BLACK)
    }
}

impl From<ColorBrush> for vello::peniko::Brush<ImageBrush<&ImageData>, &Gradient> {
    fn from(ColorBrush(value): ColorBrush) -> Self {
        value.into()
    }
}

#[derive(Default)]
pub struct Renderer {
    scene: Scene,
    font_cx: FontContext,
    layout_cx: LayoutContext<ColorBrush>,
}

impl Renderer {
    #[must_use]
    pub fn draw_scene(&mut self, _state:&RenderState, input_state:&InputState, game_state:&mut GameState, camera:&Camera, window:&Window) -> &Scene {
        self.scene.reset();
        game_state.draw(self, input_state, window, camera);
        &self.scene
    }
}

