use educe::Educe;
use macros::parse_color;
use parley::{FontContext, LayoutContext};
use vello::{Scene, kurbo::{Point, Rect, Vec2}, peniko::{Color, Gradient, ImageBrush, ImageData}};
use vello_common::color::HueDirection;

pub const BG_COLOR:Color = parse_color!("#161e4e");

use crate::{game::{GameState, PlayStateState, Player}, space::{Camera, Screen, Space, World}, ui::layout::Positioned, window::Window};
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

#[derive(Clone, Educe)]
#[educe(Default)]
struct DrawSceneState {
    #[educe(Default=crate::board::BOARD_SIZE)]
    scale: f64,
    pos: World<Point>,
    layer: usize,
    #[educe(Default=true)]
    matching_mouse_position: bool,
    #[educe(Default=true)]
    in_domain_x: bool,
    in_domain_o: bool,
    filled: Option<Option<Player>>,
}

impl Renderer {
    #[must_use]
    pub fn draw_scene(&mut self, _state:&RenderState, input_state:&InputState, game_state:&mut GameState, camera:&Camera, window:&Window) -> &Scene {
        self.scene.reset();
        match game_state {
            GameState::Start(start_state) => {
                start_state.dialog.draw(self, window);
            },
            GameState::Play(play_state) => {
                for (value, s) in play_state.board.iter_terminal_visible(
                    || DrawSceneState {
                            matching_mouse_position: input_state.mouse_board_position.is_some(),
                            in_domain_x: !matches!(play_state.state, PlayStateState::End(_)),
                            in_domain_o: !matches!(play_state.state, PlayStateState::End(_)),
                            ..Default::default()
                        },
                    |prev, direction, layer| {
                        let scale = prev.scale / 3.;
                        let matching_mouse_position = prev.matching_mouse_position && input_state.mouse_board_position.as_ref().is_some_and(|p| p.matches_at(direction, prev.layer));
                        let domain_x = play_state.get_domain(Player::X);
                        let in_domain_x = prev.in_domain_x && (domain_x.depth() <= prev.layer || domain_x.matches_at(direction, prev.layer));
                        let domain_o = play_state.get_domain(Player::O);
                        let in_domain_o = prev.in_domain_o && (domain_o.depth() <= prev.layer || domain_o.matches_at(direction, prev.layer));
                        let filled = prev.filled.or_else(|| layer.value.into());
                        DrawSceneState {
                            scale, pos: prev.pos + direction * scale, layer: prev.layer + 1,
                            matching_mouse_position, in_domain_x, in_domain_o, filled
                        }
                    }
                ) {
                    let half_size = Vec2::new(0.5, 0.5).wrapped() * s.scale;
                    let rect = World::<Rect>::from_points(s.pos - half_size, s.pos + half_size);
                    let mut fill = match (s.in_domain_x, s.in_domain_o, s.filled) {
                        (true, true, None) => parse_color!("#ffffff44"),
                        (true, false, None) => Player::color(Some(Player::X)).with_alpha(0.2),
                        (false, true, None) => Player::color(Some(Player::O)).with_alpha(0.2),
                        (false, false, None) => parse_color!("#0000"),
                        (_, _, Some(player)) => Player::color(player).with_alpha(0.4),
                    };
                    if s.matching_mouse_position {
                        fill = fill.lerp(Color::WHITE, 0.2, HueDirection::Shorter);
                    }
                    self.draw_rect(draw::DrawRectArgs {
                        rect, style: draw::Style { stroke: Some((s.scale * 0.05, Color::WHITE)), fill: Some(fill) },
                    }, &camera);
                    if let Some(image) = value.image() {
                        self.draw_image(draw::DrawImageArgs { rect, image, alpha: 1.0 }, &camera);
                    }
                }
                match play_state.state {
                    PlayStateState::Play => {
                        self.draw_text_immediate(Screen::<Point>::new(20., 20.), draw::BuildTextArgs {
                            text: &format!("turn: {:?}", play_state.turn), font_size: 100., color: Player::color(Some(play_state.turn)), center: (false, false)
                        }, ());
                    },
                    PlayStateState::ExpandPrompt(ref mut prompt) => {
                        prompt.popup.draw(self, window);
                    },
                    PlayStateState::End(ref mut end_state) => {
                        end_state.draw(self, camera, window);
                    }
                }
                play_state.home_button.draw(self, window);
                play_state.save_button.draw(self, window);
            },
        }
        &self.scene
    }
}

