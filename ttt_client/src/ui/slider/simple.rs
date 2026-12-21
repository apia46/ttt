use std::range::RangeInclusive;

use vello::{kurbo::{Line, Point, Rect}, peniko::Color};

use crate::{input::{InputState, MouseInput}, render::Renderer, space::{Context, Contexted, offset::OffsetContext}, ui::{self, Draw, HasContext, Interact, Union, label::{self, Label, NewLabelArgs}, slider::{NewSliderArgs, Slider}}};

pub struct SimpleSlider<T:Context> {
    inner: Slider<T>,
    value_indicator: Label<(T, OffsetContext)>,
    to_string: fn(usize)->String,
}

pub struct NewSimpleSliderArgs<T:Context> {
    pub line: Contexted<Line, T>,
    pub range: RangeInclusive<usize>,
    pub value: usize,
    pub disabled: bool,
    pub style: Style,
    pub to_string: fn(usize)->String,
}

#[derive(Clone, Copy)]
pub struct Style {
    pub back_color: Color,
    pub fill_color: Color,
    pub knob_color: Color,
    pub text_color: Color,
    pub font_size: f32,
}

impl From<ui::Style> for Style {
    fn from(value: ui::Style) -> Self {
        let ui::Style { slider_back_color, fill_color, text_color, button_font_size, .. } = value;
        Style { back_color:slider_back_color, fill_color, knob_color:text_color, text_color, font_size:button_font_size }
    }
}

impl<T:Context> SimpleSlider<T> {
    pub fn new(args:NewSimpleSliderArgs<T>) -> Self {
        let NewSimpleSliderArgs { line, range, value, disabled, style, to_string } = args;
        let Style { back_color, fill_color, knob_color, text_color, font_size } = style;
        SimpleSlider {
            inner: Slider::new(NewSliderArgs { line, range, back_color, fill_color, knob_color, value, disabled }),
            value_indicator: Label::new(NewLabelArgs {
                text: (to_string)(value), position: Contexted::<Point, _>::new(0., -20.),
                style: label::Style { font_size, text_color }, center: (true, true),
            }), to_string
        }
    }

    pub fn mouse_input(&mut self, input:&mut MouseInput) {
        self.inner.mouse_input(input);
    }

    pub fn value(&self) -> usize {
        self.inner.value
    }
}

impl<T:Context> HasContext for SimpleSlider<T> {
    type Ctx = T;
}

impl<T:Context> Draw for SimpleSlider<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        self.inner.draw(renderer, state);
        self.value_indicator.draw(renderer, (state, self.inner.knob_position().to_vec2().to_inner()));
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, T>> {
        let a = self.value_indicator.get_rect(renderer).map(|r| r.out(self.inner.knob_position().to_vec2().to_inner()));
        let b = self.inner.get_rect(renderer);
        a.union(b)
    }
}

impl<T:Context> Interact for SimpleSlider<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:T::State<'_>) {
        self.inner.mouse_moved(input_state, state);
        self.value_indicator.text = (self.to_string)(self.inner.value);
    }
}

