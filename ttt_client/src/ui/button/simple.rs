use vello::{kurbo::Rect, peniko::Color};

use crate::{input::{InputState, MouseInput}, render::{Renderer, draw}, space::{Context, Contexted}, ui::{self, Draw, HasContext, Interact, Populate, button::{Button, NewButtonArgs}}};

/// a simple button that makes its text the first time its rendered
pub struct SimpleButton<'a, T:Context> {
    inner: Button<T>,
    text: &'a str,
    style: Style,
}

pub struct NewSimpleButtonArgs<'a, T:Context> {
    pub rect: Contexted<Rect, T>,
    pub text: &'a str,
    pub style: Style,
    pub disabled: bool,
}

#[derive(Clone, Copy)]
pub struct Style {
    pub fill_color: Color,
    pub hover_fill_color: Color,
    pub border_color: Color,
    pub text_color: Color,
    pub font_size: f32,
}

impl From<ui::Style> for Style {
    fn from(value: ui::Style) -> Self {
        let ui::Style {
            fill_color, hover_fill_color, border_color, text_color,
            button_font_size:font_size, ..
        } = value;
        Style { fill_color, hover_fill_color, border_color, text_color, font_size }
    }
}

impl<'a, T:Context> SimpleButton<'a, T> {
    pub fn new(args:NewSimpleButtonArgs<'a, T>) -> Self {
        let NewSimpleButtonArgs { rect, text, style,  disabled } = args;
        SimpleButton {
            inner: Button::new(NewButtonArgs { rect, fill_color: style.fill_color, border_color: style.border_color, text: None, disabled}), text, style, 
        }
    }

    pub fn mouse_input(&mut self, input:&mut MouseInput) -> bool {
        self.inner.mouse_input(input)
    }
}

impl<T:Context> HasContext for SimpleButton<'_, T> {
    type Ctx = T;
}

impl<T:Context> Draw for SimpleButton<'_, T> {
    fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        self.inner.text.populate(renderer, draw::BuildTextArgs {
            text: self.text, font_size: self.style.font_size, color: self.style.text_color, center: (true, true)
        });
        self.inner.draw(renderer, state);
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, T>> {
        self.inner.get_rect(renderer)
    }
}

impl<T:Context> Interact for SimpleButton<'_, T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:T::State<'_>) {
        self.inner.mouse_moved(input_state, state);
        self.inner.fill_color = if self.inner.hovered() { self.style.hover_fill_color } else { self.style.fill_color };
    }
}

