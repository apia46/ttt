use std::ops::{Deref, DerefMut};

use vello::kurbo::{Rect, Vec2};

use crate::{input::InputState, render::Renderer, space::{Context, Contexted}, ui::{Draw, DrawOffset, HasContext, Interact}};

/// a thing that manages the offset of a thing
/// not really sure what to call this
pub struct Item<T:DrawOffset> {
    position: Vec2,
    inner: T,
}

pub trait Positionable : Draw {
    fn set_origin(&mut self, to:Vec2, renderer:&mut Renderer) -> Option<Contexted<Rect, Self::Ctx>>;
}

impl<T:DrawOffset> HasContext for Item<T> {
    type Ctx = T::InnerCtx;
}

impl<T:DrawOffset> Draw for Item<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:<T::InnerCtx as Context>::State<'_>) {
        self.inner.draw(renderer, (state, self.position));
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, T::InnerCtx>> {
        self.inner.get_rect(renderer).map(|r| r.out(self.position))
    }
}

impl<T:DrawOffset + Interact> Interact for Item<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:<T::InnerCtx as Context>::State<'_>) {
        self.inner.mouse_moved(input_state, (state, self.position));
    }
}

impl<T:DrawOffset> From<T> for Item<T> {
    fn from(value: T) -> Self {
        Item { position: Vec2::ZERO, inner: value }
    }
}

impl<T:DrawOffset> Deref for Item<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<T:DrawOffset> DerefMut for Item<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl<T:DrawOffset> Positionable for Item<T> {
    fn set_origin(&mut self, to:Vec2, renderer:&mut Renderer) -> Option<Contexted<Rect, T::InnerCtx>> {
        let rect = self.inner.get_rect(renderer);
            if let Some(rect) = rect {
            let offset = rect.as_ref().origin().to_vec2();
            self.position = to - offset;
            Some(rect.out(self.position))
        } else { None }
    }
}

impl<T:DrawOffset + Default> Default for Item<T> {
    fn default() -> Self {
        T::default().into()
    }
}

