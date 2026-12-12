use vello::{kurbo::Rect, peniko::Color};

use crate::{input::{InputState, MouseInput}, render::{Renderer, draw::{self, TextLayout}}, space::{Context, Contexted}, ui::{Draw, HasContext, Interact, InteractState}};

pub mod simple;

pub struct Button<T:Context> {
    pub rect: Contexted<Rect, T>,
    pub fill_color: Color,
    pub border_color: Color,
    pub text: Option<TextLayout>,
    pub disabled: bool, // not fully implemented
    interact_state: InteractState,
}

pub struct NewButtonArgs<T:Context> {
    pub rect: Contexted<Rect, T>,
    pub fill_color: Color,
    pub border_color: Color,
    pub text: Option<TextLayout>,
    pub disabled: bool,
}

impl<T:Context> Button<T> {
    pub fn new(args:NewButtonArgs<T>) -> Self {
        let NewButtonArgs { rect, fill_color, border_color, text, disabled } = args;
        Button { rect, fill_color, border_color, text, disabled, interact_state: InteractState::Unhovered }
    }

    /// returns whether or not the button was triggered
    pub fn mouse_input(&mut self, input:&mut MouseInput) -> bool {
        if !self.disabled { self.interact_state.update_input(input) } else { false }
    }

    pub fn hovered(&self) -> bool {
        self.interact_state.hovered()
    }
}

impl<T:Context> HasContext for Button<T> {
    type Ctx = T;
}

impl<T:Context> Draw for Button<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>){
        renderer.draw_rect(draw::DrawRectArgs {
            rect: self.rect,
            style: draw::Style { stroke: Some((4., self.border_color)), fill: Some(self.fill_color) }
        }, state);
        if let Some(layout) = &self.text {
            renderer.draw_text(self.rect.center(), layout, state);
        }
    }

    fn get_rect(&mut self, _renderer:&mut Renderer) -> Option<Contexted<Rect, T>> {
        Some(self.rect)
    }
}

impl<T:Context> Interact for Button<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:T::State<'_>) {
        self.interact_state.update_hover(self.rect.contains(input_state.mouse_position.convert(state)));
    }
}

