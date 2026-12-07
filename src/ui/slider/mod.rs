use std::range::RangeInclusive;

use vello::{kurbo::{Circle, Line, Point, Rect, Vec2}, peniko::Color};

use crate::{input::{InputState, MouseInput}, render::{Renderer, draw}, space::{Context, Contexted, Space}, ui::{Draw, FourInteractState, Interact}, util::RangeLerp};

const LINE_RADIUS:f64 = 4.;
const KNOB_RADIUS:f64 = 8.;
const KNOB_STROKE:f64 = 2.;

pub mod simple;

/// only horizontal lines for now
#[non_exhaustive]
pub struct Slider<T:Context> {
    pub line: Contexted<Line, T>,
    pub range: RangeInclusive<usize>,
    pub back_color: Color,
    pub fill_color: Color,
    pub knob_color: Color,
    pub value: usize,
    pub disabled: bool, // not fully implemented
    interact_state: FourInteractState,
}

pub struct NewSliderArgs<T:Context> {
    pub line: Contexted<Line, T>,
    pub range: RangeInclusive<usize>,
    pub back_color: Color,
    pub fill_color: Color,
    pub knob_color: Color,
    pub value: usize,
    pub disabled: bool,
}

impl<T:Context> Slider<T> {
    pub fn new(args:NewSliderArgs<T>) -> Self {
        let NewSliderArgs { line, range, back_color, fill_color, knob_color, value, disabled } = args;
        Slider { line, range, back_color, fill_color, knob_color, value, disabled, interact_state: FourInteractState::default() }
    }

    fn knob_position(&self) -> Contexted<Point, T> {
        self.line.along(self.range.unlerp(self.value))
    }

    pub fn mouse_input(&mut self, input:&mut MouseInput) {
        if !self.disabled { self.interact_state.update_input(input); }
    }
}

impl<T:Context> Draw<T> for Slider<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        renderer.draw_line(draw::DrawLineArgs {
            line: self.line, stroke: (LINE_RADIUS*2., self.back_color)
        }, state);
        renderer.draw_line(draw::DrawLineArgs {
            line: Contexted::<Line, T>::new(self.line.start(), self.knob_position()), stroke: (LINE_RADIUS*2., self.fill_color)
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

    fn get_rect(&mut self, _renderer:&mut Renderer) -> Option<Contexted<Rect, T>> {
        let offset = Vec2::new(KNOB_RADIUS, KNOB_RADIUS).wrapped();
        Some(Contexted::from_points(self.line.map(|f| f.p0) - offset, self.line.map(|f| f.p1) + offset))
    }
}

impl<T:Context> Interact<T> for Slider<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:T::State<'_>) {
        let mouse_position = input_state.mouse_position.convert(state);
        if self.interact_state.pressed {
            self.value = self.range.lerp(self.line.project_clamped(mouse_position));
        }
        self.interact_state.update_hover(
            self.line.distance_squared(mouse_position) < LINE_RADIUS.powi(2)
            || self.knob_position().distance_squared(mouse_position) < KNOB_RADIUS.powi(2)
        );
    }
}

