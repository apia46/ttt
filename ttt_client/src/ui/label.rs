use macros::HasContext;
use vello::{kurbo::{Point, Rect, Size}, peniko::Color};

use crate::{render::{Renderer, draw::{self, TextLayout}}, space::{Context, Contexted, Space}, ui::{self, Draw}};

#[derive(Debug, HasContext)]
pub struct Label<T:Context> {
    pub text: String,
    pub position: Contexted<Point, T>,
    style: Style,
    pub center: (bool, bool),
    displayed: Option<(TextLayout, String, bool)>,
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
    pub fn preset(text:impl Into<String>, style:ui::Style) -> Self {
        Label::new(NewLabelArgs { text: text.into(), position: Point::ZERO.wrapped(), style: style.into(), center: (false, false) })
    }

    pub fn new(args:NewLabelArgs<T>) -> Self {
        let NewLabelArgs { text, position, style, center } = args;
        Label { text, position, style, center, displayed: None }
    }

    pub fn width(&self) -> f64 {
        self.displayed.as_ref().map_or_default(|(l, _, _)| l.width() as f64)
    }

    fn update_layout(&mut self, renderer:&mut Renderer) -> &mut TextLayout {
        match self.displayed {
            Some((ref mut layout, ref mut text, true)) => {
                if *text != self.text {
                    *text = self.text.clone();
                    *layout = renderer.build_text(draw::BuildTextArgs {
                        text: &self.text, font_size: self.style.font_size, color: self.style.text_color, center: self.center
                    });
                }
                layout
            },
            _ => {
                let layout = renderer.build_text(draw::BuildTextArgs {
                    text: &self.text, font_size: self.style.font_size, color: self.style.text_color, center: self.center
                });
                &mut self.displayed.insert((layout, self.text.clone(), true)).0
            }
        }
    }

    fn invalidate(&mut self) {
        self.displayed.as_mut().map(|t| t.2 = false);
    }

    pub fn set_text_color(&mut self, color:Color) {
        if self.style.text_color != color {
            self.style.text_color = color;
            self.invalidate();
        }
    }
}

impl<T:Context> Draw for Label<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        let position = self.position;
        let layout = self.update_layout(renderer);
        renderer.draw_text(position, layout, state);
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, T>> {
        let mut position = self.position;
        let layout = self.update_layout(renderer);
        let width = layout.width() as f64;
        let height = layout.height() as f64;
        if self.center.0 { position.as_mut().x += -0.5*width;  }
        if self.center.1 { position.as_mut().y += -0.5*height; }
        Some(Contexted::from_origin_size(position, Size::new(width, height).wrapped()))
    }
}

