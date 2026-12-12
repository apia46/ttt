use vello::{kurbo::{Rect, Vec2}, peniko::Color};

use crate::{render::{Renderer, draw::{self, TextLayout}}, space::{Context, Contexted, Space}, ui::{Draw, HasContext}};

pub mod choice;

#[non_exhaustive]
pub struct Popup<T:Context> {
    pub rect: Contexted<Rect, T>,
    pub fill_color: Color,
    pub border_color: Color,
    pub text: Option<TextLayout>,
}

pub struct NewPopupArgs<T:Context> {
    pub rect: Contexted<Rect, T>,
    pub fill_color: Color,
    pub border_color: Color,
    pub text: Option<TextLayout>,
}

impl<T:Context> Popup<T> {
    pub fn new(args:NewPopupArgs<T>) -> Self {
        let NewPopupArgs { rect, fill_color, border_color, text } = args;
        Popup { rect, fill_color, border_color, text }
    }
}

impl<T:Context> HasContext for Popup<T> {
    type Ctx = T;
}

impl<T:Context> Draw for Popup<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        renderer.draw_rect(draw::DrawRectArgs {
            rect: self.rect, style: draw::Style { stroke: Some((4., self.border_color)), fill: Some(self.fill_color) }
        }, state);
        if let Some(layout) = &self.text {
            renderer.draw_text(self.rect.center() + Vec2::new(0., -20.).wrapped(), layout, state);
        }
    }

    fn get_rect(&mut self, _renderer:&mut Renderer) -> Option<Contexted<Rect, T>> {
        Some(self.rect)
    }
}

