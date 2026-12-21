use either::Either::{self, Left, Right};
use vello::{kurbo::Rect, peniko::Color};
use winit::event::{ElementState, MouseButton};

use crate::{input::{InputState, MouseInput}, render::{Renderer, draw::{self, TextLayout}}, space::{Context, Contexted, offset::OffsetContext}};

pub mod layout;

pub mod label;
pub mod button;
pub mod slider;
pub mod switch;
pub mod popup;
pub mod container;
pub mod panel;

#[derive(Clone, Copy)]
pub struct Style {
    pub fill_color: Color,
    pub hover_fill_color: Color,
    pub border_color: Color,
    pub text_color: Color,
    pub slider_back_color: Color,
    pub accent_confirm_color: Color,
    pub accent_decline_color: Color,
    pub font_size: f32,
    pub button_font_size: f32,
    pub small_font_size: f32,
}

#[derive(Clone, Copy)]
pub enum InteractState {
    Hovered { pressed: bool },
    Unhovered,
}

// an interact state with four values - it can be pressed while not hovered
#[derive(Clone, Copy, Default)]
pub struct FourInteractState {
    pub hovered: bool,
    pub pressed: bool,
}

impl InteractState {
    pub fn update_hover(&mut self, hovered:bool) {
        *self = match (*self, hovered) {
            (InteractState::Unhovered, true) => InteractState::Hovered { pressed: false },
            (InteractState::Hovered { .. }, false) => InteractState::Unhovered,
            _ => return
        };
    }

    /// returns whether or not this was triggered, if that matters
    pub fn update_input(&mut self, input:&mut MouseInput) -> bool {
        if let InteractState::Hovered { pressed } = self {
            match input {
                MouseInput { state, button: MouseButton::Left, consumed: false } => {
                    input.consumed = true;
                    match state {
                        ElementState::Pressed => { *pressed = true; },
                        ElementState::Released => { *pressed = false; return true; },
                    }
                },
                _ => {},
            }
        }
        false
    }

    pub fn hovered(&self) -> bool {
        matches!(self, InteractState::Hovered { .. })
    }
}

impl FourInteractState {
    /// returns whether or not this is hovered
    pub fn update_hover(&mut self, hovered:bool) -> bool {
        self.hovered = hovered;
        hovered
    }

    /// returns whether or not this was triggered, if that matters
    pub fn update_input(&mut self, input:&mut MouseInput) -> bool {
        let (pressed, triggered) = match (input, self.pressed, self.hovered) {
            (MouseInput { state: ElementState::Released, button: MouseButton::Left, consumed: false }, true, true) => (false, true),
            (MouseInput { state: ElementState::Released, button: MouseButton::Left, consumed: _ }, _, _) => (false, false),
            (MouseInput { state: ElementState::Pressed, button: MouseButton::Left, consumed: false }, _, true) => (true, false),
            _ => (self.pressed, false)
        };
        self.pressed = pressed;
        triggered
    }
}

pub trait HasContext {
    type Ctx : Context;
}

pub trait Draw : HasContext {
    fn draw(&mut self, renderer:&mut Renderer, state:<Self::Ctx as Context>::State<'_>);
    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, Self::Ctx>>;
}

pub trait Interact : Draw {
    fn mouse_moved(&mut self, input_state:&InputState, state:<Self::Ctx as Context>::State<'_>);
}

pub trait Union : Copy {
    fn union(&self, other: Self) -> Self;
}

impl<T:Context> Union for Option<Contexted<Rect, T>> {
    fn union(&self, other: Self) -> Self {
        match (*self, other) {
            (Some(a), Some(b)) => Some(a.union(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }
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

impl<T:HasContext> HasContext for Option<T> {
    type Ctx = T::Ctx;
}

impl<T:Draw> Draw for Option<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:<Self::Ctx as Context>::State<'_>) {
        if let Some(inner) = self {
            inner.draw(renderer, state);
        }
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, Self::Ctx>> {
        self.as_mut().and_then(|inner| inner.get_rect(renderer))
    }
}

impl<T:Interact> Interact for Option<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:<T::Ctx as Context>::State<'_>) {
        if let Some(inner) = self {
            inner.mouse_moved(input_state, state);
        }
    }
}

impl<T:HasContext<Ctx=V>, U:HasContext<Ctx=V>, V:Context> HasContext for Either<T, U> {
    type Ctx = V;
}

impl<T:Draw<Ctx=V>, U:Draw<Ctx=V>, V:Context> Draw for Either<T, U> {
    fn draw(&mut self, renderer:&mut Renderer, state:V::State<'_>) {
        match self {
            Left(inner) => inner.draw(renderer, state),
            Right(inner) => inner.draw(renderer, state),
        }
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, V>> {
        match self {
            Left(inner) => inner.get_rect(renderer),
            Right(inner) => inner.get_rect(renderer),
        }
    }
}

// not sure how useful this is
impl<T:Interact<Ctx=V>, U:Interact<Ctx=V>, V:Context> Interact for Either<T, U> {
    fn mouse_moved(&mut self, input_state:&InputState, state:V::State<'_>) {
        match self {
            Left(inner) => inner.mouse_moved(input_state, state),
            Right(inner) => inner.mouse_moved(input_state, state),
        }
    }
}

impl<T:HasContext, U> HasContext for Result<T, U> {
    type Ctx = T::Ctx;
}

impl<T:Draw<Ctx=V>, U:Draw<Ctx=V>, V:Context> Draw for Result<T, U> {
    fn draw(&mut self, renderer:&mut Renderer, state:V::State<'_>) {
        match self {
            Ok(inner) => inner.draw(renderer, state),
            Err(inner) => inner.draw(renderer, state),
        }
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, V>> {
        match self {
            Ok(inner) => inner.get_rect(renderer),
            Err(inner) => inner.get_rect(renderer),
        }
    }
}

impl<T:Interact<Ctx=V>, U:Draw<Ctx=V>, V:Context> Interact for Result<T, U> {
    fn mouse_moved(&mut self, input_state:&InputState, state:<T::Ctx as Context>::State<'_>) {
        match self {
            Ok(inner) => inner.mouse_moved(input_state, state),
            Err(_) => {},
        }
    }
}

// bizarre marker trait thing
pub trait DrawOffset : Draw<Ctx=(Self::InnerCtx, OffsetContext)> {
    type InnerCtx : Context;
}

impl<T:Draw<Ctx=(U, OffsetContext)>, U:Context> DrawOffset for T {
    type InnerCtx = U;
}

#[allow(unused)]
pub enum FlowDirection { Vertical, Horizontal }

