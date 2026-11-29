use vello::{kurbo::{Point, Vec2}, peniko::Color};

use crate::{input::{InputState, MouseInput}, render::Renderer, space::{Context, Contexted, Space}, ui::{self, label::{self, Label, NewLabelArgs}, switch::{NewSwitchArgs, Switch}}};

pub struct LabelledSwitch<T:Context> {
    inner: Switch<T>,
    text_off: &'static str,
    text_on: &'static str,
    label: Label<T>,
}

pub struct NewLabelledSwitchArgs<T:Context> {
    pub position: Contexted<Point, T>,
    pub value: bool,
    pub style: Style,
    pub disabled: bool,
    pub text_off: &'static str,
    pub text_on: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub back_color: Color,
    pub fill_color: Color,
    pub knob_color: Color,
    pub font_size: f32,
    pub text_color: Color,
}

impl From<ui::Style> for Style {
    fn from(value: ui::Style) -> Self {
        let ui::Style { slider_back_color, fill_color, font_size, text_color, .. } = value;
        Style { back_color:slider_back_color, fill_color, knob_color:text_color, font_size, text_color }
    }
}

impl<T:Context> LabelledSwitch<T> {
    pub fn new(args:NewLabelledSwitchArgs<T>) -> Self {
        let NewLabelledSwitchArgs { position, value, style, disabled, text_off, text_on } = args;
        let Style { back_color, fill_color, knob_color, font_size, text_color } = style;
        LabelledSwitch {
            inner: Switch::new(NewSwitchArgs { position, value, back_color, fill_color, knob_color, disabled }),
            text_off, text_on,
            label: Label::new(NewLabelArgs {
                text: if value { text_on } else { text_off }.into(), position: position+Vec2::new(40., 0.).wrapped(),
                style: label::Style { font_size, text_color }, center: (false, true)
            })
        }
    }

    pub fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        self.inner.draw(renderer, state);
        self.label.draw(renderer, state);
    }

    pub fn mouse_moved(&mut self, input_state:&InputState, state:T::State<'_>) -> bool {
        self.inner.mouse_moved(input_state, state)
    }

    pub fn mouse_input(&mut self, input:&mut MouseInput) -> Option<bool> {
        let result = self.inner.mouse_input(input);
        if let Some(value) = result {
            self.label.text = if value { self.text_on } else { self.text_off }.into()
        }
        result
    }
}

