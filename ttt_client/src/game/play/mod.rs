use std::time::Duration;

use educe::Educe;
use serde::{Deserialize, Serialize};
use vello::{kurbo::{Point, Rect, Size, Vec2}, peniko::Color};
use vello_common::color::HueDirection;

use ttt_core::{Player, Value, Direction, Position};

use crate::{board::{BoardState, position::PositionExtend}, game::{play::{timer::Timer, top_widget::TopWidget, undo::UndoState}, start_dialog::StartDialog}, space::anchor::TopMiddle};
use crate::game::STYLE;
use crate::input::{InputState, MouseInput};
use crate::render::{Renderer, draw};
use crate::space::{Camera, Context, Contexted, Space, World, anchor::{BottomMiddle, BottomRight, ScreenAnchor, ScreenAnchorContext}, offset::OffsetContext};
use crate::ui::{Draw, HasContext, Interact, button::simple::{NewSimpleButtonArgs, SimpleButton}, layout::{Layout, anchor::Anchor, item}, popup::choice::{self, ChoicePopup, NewChoicePopupArgs}};
use crate::window::Window;

mod domain;
mod end;
mod undo;
mod timer;
mod top_widget;

use domain::Domain;
pub use end::EndState;
use macros::{make_layout};
use macros::parse_color;

#[must_use]
pub fn color(player:Option<Player>) -> Color {
    match player {
        None => parse_color!("#ff00ff"),
        Some(Player::X) => parse_color!("#00ffff"),
        Some(Player::O) => parse_color!("#ff0066"),
    }
}


#[derive(Serialize, Deserialize)]
pub struct PlayState {
    pub board: BoardState,
    pub turn: Player,
    pub timer: Option<Timer>,
    undo_state: UndoState,
    domain: Domain,
    state: PlayStateState,
    expand_denied: bool,
    #[serde(skip, default="top_widget")]
    top_widget: Anchor<Layout<TopWidget<(ScreenAnchorContext<TopMiddle>, OffsetContext)>>, TopMiddle>,
    #[serde(skip, default="bottom_right_buttons")]
    bottom_right_buttons: Anchor<Layout<BottomRightButtons<(ScreenAnchorContext<BottomRight>, OffsetContext)>>, BottomRight>,
}

#[derive(Educe)]
#[educe(Default)]
pub struct BottomRightButtons<T:Context> {
    #[educe(Default=br_button("Home", 40.).into())]
    home_button: item!(SimpleButton<'static, T>),
    #[educe(Default=br_button("Undo", 40.).into())]
    undo_button: item!(SimpleButton<'static, T>),
    #[educe(Default=br_button("Save", 40.).into())]
    save_button: item!(SimpleButton<'static, T>),
    #[educe(Default=br_button("Save & Exit", 100.).into())]
    save_and_exit_button: item!(SimpleButton<'static, T>),
    #[educe(Default=br_button("Exit", 40.).into())]
    exit_button: item!(SimpleButton<'static, T>),
}

impl<T:Context> HasContext for BottomRightButtons<T> {
    type Ctx = T;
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
fn top_widget<T:Context>() -> Anchor<Layout<TopWidget<(T, OffsetContext)>>, TopMiddle> {
    Anchor::new(top_widget::top_widget(), Point::new(0., 10.).wrapped())
}

#[must_use]
fn bottom_right_buttons<T:Context>() -> Anchor<Layout<BottomRightButtons<(T, OffsetContext)>>, BottomRight> {
    Anchor::new(make_layout!(_:BottomRightButtons<(T, OffsetContext)>, _, horiz(10.) {
        exit_button+i, save_and_exit_button+i, save_button+i, undo_button+i, home_button+i,
    }), Point::new(-10., -10.).wrapped())
}

#[must_use]
fn br_button<T:Context>(text:&'static str, width: f64) -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Contexted::from_center_size(Point::ZERO.wrapped(), Size::new(width, 40.).wrapped()),
        text: text, style: STYLE.into(), disabled: false,
    })
}

pub enum Outcome { Save, SaveAndExit, GameEnd }

impl PlayState {
    #[must_use]
    pub fn new<T:Context>(config:&StartDialog<T>) -> Self {
        let fixed_size = config.fixed_size();
        let seperate_domains = config.seperate_domains();
        let timer = config.timer();
        let (board, domain_pos) = {
            if let Some(size) = fixed_size {
                let mut board = BoardState::new(size);
                let domain_pos = vec![Direction::MM; size-1].into();
                board.board.expand_or_create_to(&domain_pos).expand_or_create();
                (board, domain_pos)
            } else { (BoardState::new(1), Position::default()) }
        };
        let domain = if seperate_domains { Domain::Seperate(domain_pos.clone(), domain_pos) } else { Domain::Shared(domain_pos) };
        PlayState {
            board,
            undo_state: UndoState::default(),
            turn: Player::X,
            timer: timer.map(|t| Timer::new(t)),
            domain,
            state: PlayStateState::Play,
            expand_denied: fixed_size.is_some(),
            top_widget: top_widget(),
            bottom_right_buttons: bottom_right_buttons(),
        }
    }

    pub fn update(&mut self) {
        let turns = self.turns();
        self.top_widget.update(turns, self.turn);
    }

    pub fn process(&mut self, delta_time:Duration) {
        if let Some(true) = self.timer.as_mut().map(|t| t.process(self.turn, delta_time)) {
            self.state = PlayStateState::End(EndState::new(Some(self.turn.other())))
        }
        self.top_widget.process(delta_time.as_secs_f64(), self.timer.as_ref());
    }

    fn next_player(&mut self) {
        self.turn = match self.turn {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }

    fn try_undo(&mut self, camera:&mut Camera, window:&Window) {
        let Some(undo) = self.undo_state.undo_stack.pop() else { return };
        undo.apply(self, camera, window);
        self.update();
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
        let mut max_layer_won = 0;
        let mut max_layer_filled = 0;
        loop {
            let layer_curr = pos_curr.get_layer_mut(&mut self.board.board, false);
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
        let previous_domain = self.domain.clone();
        let new_state = if max_layer_filled > max_layer_won && max_layer_filled == self.board.layers {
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
        let previous_state = std::mem::replace(&mut self.state, new_state);
        self.undo_state.turn_passed(position.clone(), previous_domain, previous_state, self.timer.clone());
        self.update();
    }

    pub fn expand_prompt_resolved(&mut self, position:Position, expand:bool) {
        let PlayStateState::ExpandPrompt(prompt) = std::mem::replace(&mut self.state, PlayStateState::Play) else { panic!() };
        let pre_expand_domain = if expand { self.board.expand(); Some(self.domain.expand()) }
        else { self.expand_denied = true; None };
        self.set_domain(if expand { position } else { position.without(0).unwrap() });
        if let Some(domain) = pre_expand_domain { self.undo_state.expanded(domain, prompt); }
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
    pub fn mouse_input(&mut self, input_state:&InputState, input:&mut MouseInput, window:&Window, camera:&mut Camera) -> Option<Outcome> {
        if self.bottom_right_buttons.home_button.mouse_input(input) { camera.home(window); }
        if self.bottom_right_buttons.undo_button.mouse_input(input) { self.try_undo(camera, window); }
        if self.bottom_right_buttons.save_button.mouse_input(input) { return Some(Outcome::Save) }
        if self.bottom_right_buttons.save_and_exit_button.mouse_input(input) { return Some(Outcome::SaveAndExit) }
        if self.bottom_right_buttons.exit_button.mouse_input(input) { return Some(Outcome::GameEnd) }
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
                    Some(choice::Outcome::Yes) => {
                        let position = std::mem::take(&mut prompt.expand_position);
                        self.expand_prompt_resolved(position, true);
                        camera.triple(window);
                    },
                    Some(choice::Outcome::No) => {
                        let position = std::mem::take(&mut prompt.expand_position);
                        self.expand_prompt_resolved(position, false);
                    },
                    None => {}
                }
            },
            PlayStateState::End(ref mut end_state) => {
                if end_state.mouse_input(input) {
                    return Some(Outcome::GameEnd)
                } else if let Some(position) = &input_state.mouse_board_position {
                    if input.consume_lclick() && position.depth() < self.board.layers {
                        position.get_layer_mut(&mut self.board.board, true).expand_or_create();
                    }
                }
            }
        }
        return None;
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
                    scale, pos: prev.pos + (direction * scale).wrapped(), layer: prev.layer + 1,
                    matching_mouse_position, in_domain_x, in_domain_o, filled
                }
            }
        ) {
            let half_size = Vec2::new(0.5, 0.5).wrapped() * s.scale;
            let rect = World::<Rect>::from_points(s.pos - half_size, s.pos + half_size);
            let mut fill = match (s.in_domain_x, s.in_domain_o, s.filled) {
                (true, true, None) => parse_color!("#ffffff44"),
                (true, false, None) => color(Some(Player::X)).with_alpha(0.2),
                (false, true, None) => color(Some(Player::O)).with_alpha(0.2),
                (false, false, None) => parse_color!("#0000"),
                (_, _, Some(player)) => color(player).with_alpha(0.4),
            };
            if s.matching_mouse_position {
                fill = fill.lerp(Color::WHITE, 0.2, HueDirection::Shorter);
            }
            renderer.draw_rect(draw::DrawRectArgs {
                rect, style: draw::Style { stroke: Some((s.scale * 0.05, Color::WHITE)), fill: Some(fill) },
            }, &camera);
            if let Some(image) = crate::board::image(value) {
                renderer.draw_image(draw::DrawImageArgs { rect, image, alpha: 1.0 }, &camera);
            }
        }
        match self.state {
            PlayStateState::Play => {},
            PlayStateState::ExpandPrompt(ref mut prompt) => {
                prompt.popup.draw(renderer, window);
            },
            PlayStateState::End(ref mut end_state) => {
                end_state.draw(renderer, camera, window);
            }
        }
        self.top_widget.pre_draw(renderer);
        self.top_widget.draw(renderer, window);
        self.bottom_right_buttons.draw(renderer, window);
    }

    pub fn expand_denied(&self) -> bool {
        self.expand_denied
    }

    pub fn turns(&self) -> usize {
        self.undo_state.undo_stack.len() / 2 + 1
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

