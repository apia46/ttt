use vello::{kurbo::Point, peniko::Color};

use crate::{render::{Renderer, draw::{self, TextLayout}}, space::{Context, Contexted}, ui};

#[derive(Debug)]
pub struct Label<T:Context> {
    pub text: String,
    pub position: Contexted<Point, T>,
    pub style: Style,
    pub center: (bool, bool),
    displayed: Option<(TextLayout, String)>,
}

pub struct NewLabelArgs<T:Context> {
    pub text: String,
    pub position: Contexted<Point, T>,
    pub style: Style,
    pub center: (bool, bool),
}

#[derive(Debug)]
pub struct Style {
    pub font_size: f32,
    pub text_color: Color,
}

impl From<ui::Style> for Style {
    fn from(value: ui::Style) -> Self {
        let ui::Style { font_size, text_color, .. } = value;
        Style { font_size, text_color }
    }
}

impl<T:Context> Label<T> {
    pub fn new(args:NewLabelArgs<T>) -> Self {
        let NewLabelArgs { text, position, style, center } = args;
        Label { text, position, style, center, displayed: None }
    }

    pub fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        match self.displayed {
            Some((ref mut layout, ref mut text)) => {
                if *text != self.text {
                    *text = self.text.clone();
                    *layout = renderer.build_text(draw::BuildTextArgs {
                        text: &self.text, font_size: self.style.font_size, color: self.style.text_color, center: self.center
                    });
                }
                renderer.draw_text(self.position, layout, state);
            },
            None => {
                let layout = renderer.draw_text_immediate(self.position, draw::BuildTextArgs {
                    text: &self.text, font_size: self.style.font_size, color: self.style.text_color, center: self.center
                }, state);
                self.displayed = Some((layout, self.text.clone()));
            }
        }
    }

    pub fn width(&self) -> f64 {
        self.displayed.as_ref().map_or_default(|(l, _)| l.width() as f64)
    }
}

