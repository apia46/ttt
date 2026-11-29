use vello::{kurbo::{Circle, Line, Point, Vec2}, peniko::Color};

use crate::{input::{InputState, MouseInput}, render::{Renderer, draw}, space::{Context, Contexted, Space}, ui::FourInteractState};

const LINE_RADIUS:f64 = 6.;
const KNOB_RADIUS:f64 = 8.;
const KNOB_STROKE:f64 = 2.;

pub mod labelled;

#[non_exhaustive]
pub struct Switch<T:Context> {
    pub position: Contexted<Point, T>,
    pub value: bool,
    pub back_color: Color,
    pub fill_color: Color,
    pub knob_color: Color,
    pub disabled: bool,
    interact_state: FourInteractState,
}

pub struct NewSwitchArgs<T:Context> {
    pub position: Contexted<Point, T>,
    pub value: bool,
    pub back_color: Color,
    pub fill_color: Color,
    pub knob_color: Color,
    pub disabled: bool,
}

impl<T:Context> Switch<T> {
    pub fn new(args:NewSwitchArgs<T>) -> Self {
        let NewSwitchArgs { position, value, back_color, fill_color, knob_color, disabled } = args;
        Switch { position, value, back_color, fill_color, knob_color, disabled, interact_state: FourInteractState::default() }
    }

    fn line(&self) -> Contexted<Line, T> {
        Contexted::<Line, T>::new(self.position, self.position + Vec2::new(20., 0.).wrapped())
    }

    fn knob_position(&self) -> Contexted<Point, T> {
        if self.value { self.line().end() } else { self.line().start() }
    }

    pub fn draw(&self, renderer:&mut Renderer, state:T::State<'_>) {
        renderer.draw_line(draw::DrawLineArgs {
            line: self.line(), stroke: (LINE_RADIUS*2., self.back_color)
        }, state);
        renderer.draw_line(draw::DrawLineArgs {
            line: Contexted::<Line, T>::new(self.line().start(), self.knob_position()), stroke: (LINE_RADIUS*2., self.fill_color)
        }, state);
        let knob_fill = match (self.interact_state.hovered, self.interact_state.pressed) {
            (_, true) => self.knob_color,
            (true, false) => self.fill_color,
            (false, false) => self.back_color,
        };
        renderer.draw_circle(draw::DrawCircleArgs {
            circle: Contexted::<Circle, T>::new(self.knob_position(), KNOB_RADIUS),
            style: draw::Style { stroke: Some((KNOB_STROKE, self.knob_color)), fill: Some(knob_fill) }
        }, state);
    }

    /// returns whether or not this is hovered
    pub fn mouse_moved(&mut self, input_state:&InputState, state:T::State<'_>) -> bool {
        let mouse_position = input_state.mouse_position.convert(state);
        self.interact_state.update_hover(
            self.line().distance_squared(mouse_position) < LINE_RADIUS.powi(2)
            || self.knob_position().distance_squared(mouse_position) < KNOB_RADIUS.powi(2)
        )
    }

    /// returns Some if the value changed
    pub fn mouse_input(&mut self, input:&mut MouseInput) -> Option<bool> {
        if self.disabled { return None }
        if self.interact_state.update_input(input) {
            self.value = !self.value;
            Some(self.value)
        } else { None }
    }
}

