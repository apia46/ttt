use vello::peniko::Color;

use crate::render::{Renderer, draw::{self, TextLayout}};

pub mod button;
pub mod popup;

#[derive(Clone, Copy)]
pub struct Style {
    pub fill_color: Color,
    pub hover_fill_color: Color,
    pub border_color: Color,
    pub text_color: Color,
    pub accent_confirm_color: Color,
    pub accent_decline_color: Color,
    pub font_size: f32,
    pub button_font_size: f32,
}

trait Populate {
    type Args<'a>;
    fn populate(&mut self, renderer:&mut Renderer, args:Self::Args<'_>);
}

impl Populate for Option<TextLayout> {
    type Args<'a> = draw::BuildTextArgs<'a>;
    fn populate(&mut self, renderer:&mut Renderer, args:Self::Args<'_>) {
        if self.is_none() {
            *self = Some(renderer.build_text(args))
        }
    }
}

