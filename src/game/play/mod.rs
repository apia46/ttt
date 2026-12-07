use educe::Educe;
use serde::{Deserialize, Serialize};
use vello::{kurbo::{Point, Rect, Size, Vec2}, peniko::Color};
use vello_common::color::HueDirection;

use crate::{board::{BoardState, Direction, LayerState, Position, Value}, game::STYLE, input::{InputState, MouseInput}, render::{Renderer, draw}, save, space::{Camera, Context, Contexted, Screen, Space, World, anchor::{BottomMiddle, BottomRight, ScreenAnchor, ScreenAnchorContext}, offset::OffsetContext}, ui::{Draw, Interact, button::simple::{NewSimpleButtonArgs, SimpleButton}, layout::{Item, Layout, anchor::Anchor, make_layout}, popup::choice::{self, ChoicePopup, NewChoicePopupArgs}}, window::Window};

mod domain;
mod end;

use domain::Domain;
pub use end::EndState;
use macros::parse_color;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Player { X, O }
impl Player {
    #[must_use]
    pub fn to_value(self) -> Value {
        match self {
            Player::X => Value::X,
            Player::O => Value::O,
        }
    }

    #[must_use]
    pub fn other(self) -> Player {
        match self {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }

    #[must_use]
    pub fn color(player:Option<Player>) -> Color {
        match player {
            None => parse_color!("#ff00ff"),
            Some(Player::X) => parse_color!("#00ffff"),
            Some(Player::O) => parse_color!("#ff0066"),
        }
    }
}

impl From<Value> for Option<Option<Player>> {
    fn from(value: Value) -> Self {
        match value {
            Value::X => Some(Some(Player::X)),
            Value::O => Some(Some(Player::O)),
            Value::Tie => Some(None),
            _ => None,
        }
    }
}

type Layouted<T> = Layout<BottomRightButtons<T>, T>;

#[derive(Serialize, Deserialize)]
pub struct PlayState {
    pub board: BoardState,
    pub turn: Player,
    domain: Domain,
    state: PlayStateState,
    expand_denied: bool,
    #[serde(skip, default="layout")]
    // i need to figure something out lmao
    bottom_right_buttons: Anchor<Layouted<(ScreenAnchorContext<BottomRight>, OffsetContext)>, ScreenAnchorContext<BottomRight>, BottomRight>,
}

#[derive(Educe)]
#[educe(Default)]
pub struct BottomRightButtons<T:Context> {
    #[educe(Default=home_button().into())]
    home_button:Item<SimpleButton<'static, (T, OffsetContext)>, T>,
    #[educe(Default=save_button().into())]
    save_button:Item<SimpleButton<'static, (T, OffsetContext)>, T>,
    #[educe(Default=save_and_exit_button().into())]
    save_and_exit_button:Item<SimpleButton<'static, (T, OffsetContext)>, T>,
}

#[derive(Default, Serialize, Deserialize)]
enum PlayStateState {
    #[default] Play,
    ExpandPrompt(ExpandPrompt),
    End(EndState),
}

#[derive(Serialize, Deserialize)]
pub struct ExpandPrompt {
    pub expand_position:Position,
    #[serde(skip)] #[serde(default="expand_popup")]
    pub popup:ChoicePopup<'static, ScreenAnchorContext<BottomMiddle>>,
}

#[must_use]
fn home_button<T:Context>() -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Contexted::from_center_size(Point::ZERO.wrapped(), Size::new(40., 40.).wrapped()),
        text: "Home", style: STYLE.into(), disabled: false,
    })
}

#[must_use]
fn save_button<T:Context>() -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Contexted::from_center_size(Point::ZERO.wrapped(), Size::new(40., 40.).wrapped()),
        text: "Save", style: STYLE.into(), disabled: false,
    })
}

#[must_use]
fn save_and_exit_button<T:Context>() -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Contexted::from_center_size(Point::ZERO.wrapped(), Size::new(100., 40.).wrapped()),
        text: "Save & Exit", style: STYLE.into(), disabled: false,
    })
}

#[must_use]
fn layout<T:Context>() -> Anchor<Layouted<(T, OffsetContext)>, T, BottomRight> {
    let items = BottomRightButtons::default();
    Anchor::new(make_layout!(items:BottomRightButtons<(T, OffsetContext)>, Point::ZERO.wrapped(), #horiz(10.) {
        save_and_exit_button : Interact, save_button : Interact, home_button : Interact,
    }), Point::new(-10., -10.).wrapped())
}

impl PlayState {
    #[must_use]
    pub fn new(fixed_size:Option<usize>, seperate_domains:bool) -> Self {
        if let Some(size) = fixed_size {
            let mut board = BoardState::new(size);
            let domain_pos = vec![Direction::MM; size-1].into();
            board.board.expand_or_create_to(&domain_pos).expand_or_create();
            let domain = if seperate_domains { Domain::Seperate(domain_pos.clone(), domain_pos) } else { Domain::Shared(domain_pos) };
            PlayState {
                board,
                turn: Player::X,
                domain,
                state: PlayStateState::Play,
                expand_denied: true,
                bottom_right_buttons: layout(),
            }
        } else {
            let mut board = BoardState::new(1);
            let domain_pos = Position::default();
            let domain = if seperate_domains { Domain::Seperate(domain_pos.clone(), domain_pos) } else { Domain::Shared(domain_pos) };
            board.board.expand_or_create();
            PlayState {
                board,
                turn: Player::X,
                domain,
                state: PlayStateState::Play,
                expand_denied: false,
                bottom_right_buttons: layout(),
            }
        }
    }

    fn next_player(&mut self) {
        self.turn = match self.turn {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }

    #[must_use]
    pub fn get_domain(&self, player:Player) -> &Position {
        self.domain.current(player)
    }

    pub fn try_place_at(&mut self, position:&Position) {
        let filled = position.get_stack(&self.board.board).iter().any(|(_, l)| l.value.is_full());
        let layer = position.get_layer_mut(&mut self.board.board, true);
        if !(layer.value == Value::Empty && position.within(&self.domain.current(self.turn)) && !filled) { return }
        layer.value = self.turn.to_value();
        // update values
        let mut pos_curr = position.out_one().unwrap();
        let mut layer_curr:&mut LayerState;
        let mut max_layer_won = 0;
        let mut max_layer_filled = 0;
        loop {
            layer_curr = pos_curr.get_layer_mut(&mut self.board.board, false);
            if let Some(value) = layer_curr.update_value_from_content() {
                if value == self.turn.to_value() { max_layer_won += 1; }
                if value.is_full() {
                    max_layer_filled += 1;
                    layer_curr.content.as_mut().unwrap().expanded = false;
                }
            }
            pos_curr = if let Some(p) = pos_curr.out_one() { p } else { break };
        }
        let this_player = self.turn;
        self.next_player();
        // if for example a [TL,TM,TR,ML] (in a layer 4 game) wins
        // the t0: you go to the t2 [TL,TM], append the winning [ML]
        // the t1: you go to the t3 [TL], append the winning [TR,ML]
        // the t2: you go to the t4 [], append the winning [TM,TR,TL]
        // the t3: if expand: now you go to [TL,TM,TR,ML] in the t5
        // if you dont expand, then you still go to [TM,TR,TL]
        // the t4: the game ends
        // if you filled more layers than you won...
        // what should happen?
        self.state = if max_layer_filled > max_layer_won && max_layer_filled == self.board.layers {
            // tie
            PlayStateState::End(EndState::new(None))
        } else if max_layer_won == self.board.layers {
            // win
            PlayStateState::End(EndState::new(Some(this_player)))
        } else if max_layer_won == self.board.layers - 1 {
            // expand prompt
            if self.expand_denied {
                self.set_domain(position.without(0).unwrap());
                PlayStateState::Play
            } else {
                PlayStateState::ExpandPrompt(ExpandPrompt::new(position.clone()))
            }
        } else {
            self.set_domain(position.without(position.depth()-max_layer_won-2).unwrap());
            PlayStateState::Play
        };
    }

    pub fn expand_prompt_resolved(&mut self, position:Position, expand:bool) {
        self.state = PlayStateState::Play;
        if expand { self.board.expand(); }
        else { self.expand_denied = true; }
        self.set_domain(if expand { position } else { position.without(0).unwrap() });
    }

    /// turn should have progressed at this point
    fn set_domain(&mut self, to:Position) {
        self.board.board.get_or_create_to(&to).get_or_create();
        let mut directions = vec![];
        for (direction, layer) in to.get_stack(&self.board.board) {
            if layer.value.is_full() { break }
            directions.push(direction);
        }
        *self.domain.current_mut(self.turn.other()) = directions.into();
        self.board.board.expand_or_create_to(&self.domain.current(self.turn)).expand_or_create();
    }

    pub fn mouse_moved(&mut self, input_state:&mut InputState, window:&Window, camera:&Camera) {
        let world_position = input_state.mouse_position.convert(camera);
        input_state.mouse_board_position = Position::from_vec2_visible(world_position.to_vec2() / crate::board::BOARD_SIZE + Vec2::new(0.5, 0.5).wrapped(), &self.board.board);
        self.bottom_right_buttons.mouse_moved(input_state, window);
        match self.state {
            PlayStateState::Play => {},
            PlayStateState::ExpandPrompt(ref mut prompt) => {
                prompt.popup.mouse_moved(input_state, window);
            },
            PlayStateState::End(ref mut end_state) => {
                end_state.mouse_moved(input_state, window);
            }
        }
    }

    // returns whether or not youre going back to the start menu
    #[must_use]
    pub fn mouse_input(&mut self, input_state:&InputState, input:&mut MouseInput, window:&Window, camera:&mut Camera) -> bool {
        if self.bottom_right_buttons.home_button.mouse_input(input) { camera.home(window); }
        if self.bottom_right_buttons.save_button.mouse_input(input) {
            if let Err(e)  = save::save(self) { println!("{e:?}"); }
        }
        if self.bottom_right_buttons.save_and_exit_button.mouse_input(input) {
            if let Err(e)  = save::save(self) { println!("{e:?}"); }
            else { return true }
        }
        match self.state {
            PlayStateState::Play => {
                if input.consume_lclick() {
                    if let Some(position) = &input_state.mouse_board_position {
                        if position.depth() == self.board.layers {
                            self.try_place_at(position);
                        } else { position.get_layer_mut(&mut self.board.board, true).expand_or_create(); }
                    }
                }
            },
            PlayStateState::ExpandPrompt(ref mut prompt) => {
                match prompt.popup.mouse_input(input) {
                    Some(choice::Result::Yes) => {
                        let position = std::mem::take(&mut prompt.expand_position);
                        self.expand_prompt_resolved(position, true);
                        camera.triple(window);
                    },
                    Some(choice::Result::No) => {
                        let position = std::mem::take(&mut prompt.expand_position);
                        self.expand_prompt_resolved(position, false);
                    },
                    None => {}
                }
            },
            PlayStateState::End(ref mut end_state) => {
                if end_state.mouse_input(input) {
                    return true;
                } else if let Some(position) = &input_state.mouse_board_position {
                    if input.consume_lclick() && position.depth() < self.board.layers {
                        position.get_layer_mut(&mut self.board.board, true).expand_or_create();
                    }
                }
            }
        }
        false
    }

    pub fn draw(&mut self, renderer:&mut Renderer, input_state:&InputState, window:&Window, camera:&Camera) {
        for (value, s) in self.board.iter_terminal_visible(
            || DrawSceneState {
                    matching_mouse_position: input_state.mouse_board_position.is_some(),
                    in_domain_x: !matches!(self.state, PlayStateState::End(_)),
                    in_domain_o: !matches!(self.state, PlayStateState::End(_)),
                    ..Default::default()
                },
            |prev, direction, layer| {
                let scale = prev.scale / 3.;
                let matching_mouse_position = prev.matching_mouse_position && input_state.mouse_board_position.as_ref().is_some_and(|p| p.matches_at(direction, prev.layer));
                let domain_x = self.get_domain(Player::X);
                let in_domain_x = prev.in_domain_x && (domain_x.depth() <= prev.layer || domain_x.matches_at(direction, prev.layer));
                let domain_o = self.get_domain(Player::O);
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
            renderer.draw_rect(draw::DrawRectArgs {
                rect, style: draw::Style { stroke: Some((s.scale * 0.05, Color::WHITE)), fill: Some(fill) },
            }, &camera);
            if let Some(image) = value.image() {
                renderer.draw_image(draw::DrawImageArgs { rect, image, alpha: 1.0 }, &camera);
            }
        }
        match self.state {
            PlayStateState::Play => {
                renderer.draw_text_immediate(Screen::<Point>::new(20., 20.), draw::BuildTextArgs {
                    text: &format!("turn: {:?}", self.turn), font_size: 100., color: Player::color(Some(self.turn)), center: (false, false)
                }, ());
            },
            PlayStateState::ExpandPrompt(ref mut prompt) => {
                prompt.popup.draw(renderer, window);
            },
            PlayStateState::End(ref mut end_state) => {
                end_state.draw(renderer, camera, window);
            }
        }
        self.bottom_right_buttons.draw(renderer, window);
    }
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

impl ExpandPrompt {
    fn new(expand_position:Position) -> Self {
        ExpandPrompt { expand_position, popup: expand_popup() }
    }
}

fn expand_popup() -> ChoicePopup<'static, ScreenAnchorContext<BottomMiddle>> {
    ChoicePopup::new(NewChoicePopupArgs {
        rect: ScreenAnchor::from_center_size(Point::new(0., -80.).wrapped(), Size::new(300., 100.).wrapped()),
        text: "Expand?", style: STYLE.into(),
    })
}

