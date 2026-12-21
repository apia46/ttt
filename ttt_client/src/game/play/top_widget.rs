use std::marker::PhantomData;

use educe::Educe;
use macros::make_layout;
use ttt_core::Player;
use vello::{kurbo::{Line, Point, Rect, Vec2}, peniko::Color};

use crate::{game::{STYLE, play}, render::Renderer, space::{Context, Contexted, Space}, ui::{Draw, HasContext, label::{self, Label, NewLabelArgs}, layout::{Layout, item}, panel::{NewPanelArgs, Panel, panel}}, util::Lerp};

#[derive(Educe)]
#[educe(Default)]
pub struct TopWidget<T:Context> {
    #[educe(Default=turn_count())]
    turn_count: panel!(Label<T>),
    #[educe(Default=player_label("Player X", Player::X).into())]
    label_x: item!(Label<T>),
    #[educe(Default=turn_indicator(Player::X).into())]
    turn_indicator_x: item!(TurnIndicator<T>),
    #[educe(Default=player_label("Player O", Player::O).into())]
    label_o: item!(Label<T>),
    #[educe(Default=turn_indicator(Player::O).into())]
    turn_indicator_o: item!(TurnIndicator<T>),
}

impl<T:Context> HasContext for TopWidget<T> {
    type Ctx = T;
}

pub fn player_label<T:Context>(text:&'static str, player:Player) -> Label<T> {
    Label::new(NewLabelArgs {
        text: text.into(), position: Point::ZERO.wrapped(),
        style: label::Style { text_color: play::color(Some(player)), ..STYLE.into() }, center: (false, false) })
}

pub fn top_widget<T:Context>() -> Layout<TopWidget<T>> {
    make_layout!(_:TopWidget<T>, Point::ZERO.wrapped(), horiz(8.) {
        $cont::vert(4.) { label_x, turn_indicator_x },
        turn_count,
        $cont::vert(4.) { label_o, turn_indicator_o },
    })
}

pub fn turn_count<T:Context>() -> panel!(Label<T>) {
    let inner = Label::new(NewLabelArgs {
        text: "Turn 1".into(), position: Point::ZERO.wrapped(), style: STYLE.into(), center: (false, false)
    });
    Panel::new(NewPanelArgs { inner, position: Point::ZERO.wrapped(), style: STYLE.into(), padding: Vec2::new(8., 4.).wrapped() })
}

impl<T:Context> TopWidget<T> {
    pub fn pre_draw(&mut self, renderer:&mut Renderer) {
        self.turn_indicator_x.width = self.label_x.get_rect(renderer).map_or(0., |r| r.to_inner().width());
        self.turn_indicator_o.width = self.label_o.get_rect(renderer).map_or(0., |r| r.to_inner().width());
    }

    pub fn update(&mut self, turn_count:usize, player:Player) {
        self.turn_count.inner.text = format!("Turn {turn_count}");
        self.turn_indicator_x.is_turn = player == Player::X;
        self.turn_indicator_o.is_turn = player == Player::O;
    }

    pub fn process(&mut self, delta_time:f64) {
        self.turn_indicator_x.process(delta_time);
        self.turn_indicator_o.process(delta_time);
    }
}

fn turn_indicator<T:Context>(player:Player) -> TurnIndicator<T> {
    TurnIndicator { color: play::color(Some(player)), is_turn: player == Player::X, t: 0., width: 0., _marker: PhantomData }
}

struct TurnIndicator<T:Context> {
    color: Color,
    is_turn: bool,
    t: f64,
    width: f64,
    _marker: PhantomData<T>,
}

impl<T:Context> HasContext for TurnIndicator<T> {
    type Ctx = T;
}

impl<T:Context> Draw for TurnIndicator<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:<Self::Ctx as Context>::State<'_>) {
        if let Some(line) = self.line() {
            renderer.draw_line(crate::render::draw::DrawLineArgs { line, stroke: (2., self.color) }, state);
        }

    }

    fn get_rect(&mut self, _renderer:&mut Renderer) -> Option<Contexted<Rect, Self::Ctx>> {
        let max_line = self.max_line().to_inner();
        let padding = Vec2::new(2., 2.);
        Some(Rect::from_points(max_line.p0 - padding, max_line.p1 + padding).wrapped())
    }
}

impl<T:Context> TurnIndicator<T> {
    fn max_line(&self) -> Contexted<Line, T> {
        Line::new(Point::ZERO, Point::new(self.width, 0.)).wrapped()
    }

    fn line(&self) -> Option<Contexted<Line, T>> {
        (self.t > 0.02).then(|| {
            let max_line = self.max_line();
            Contexted::<Line, T>::new(max_line.along(0.5 - self.t/2.), max_line.along(0.5 + self.t/2.))
        })
    }

    fn process(&mut self, delta_time:f64) {
        let target = if self.is_turn { 1. } else { 0. };
        if (target - self.t).abs() < 0.02 {
            self.t = target;
        } else {
            self.t = (1.-(1e-7_f64).powf(delta_time)).lerp(self.t, target);
        }
    }
}

