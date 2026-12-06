use std::{marker::PhantomData, ops::{Deref, DerefMut}};

use vello::kurbo::{Rect, Vec2};

use crate::{input::InputState, render::Renderer, space::{Context, Contexted, offset::OffsetContext}, ui::{Draw, Interact}};

pub struct Item<T:Draw<(U, OffsetContext)>, U:Context> {
    position: Vec2,
    inner: T,
    _context: PhantomData<U>,
}

pub trait ItemsHolder<T:Context> {
    fn interacts(&mut self) -> impl IntoIterator<Item=&mut dyn Interact<T>>;
}

pub trait Positionable<T:Context> : Draw<T> {
    fn set_origin(&mut self, to:Vec2, renderer:&mut Renderer) -> Contexted<Rect, T>;
}

impl<T:Draw<(U, OffsetContext)>, U:Context> Draw<U> for Item<T, U> {
    fn draw(&mut self, renderer:&mut Renderer, state:U::State<'_>) {
        self.inner.draw(renderer, (state, self.position));
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Contexted<Rect, U> {
        self.inner.get_rect(renderer).out(self.position)
    }
}

impl<T:Draw<(U, OffsetContext)> + Interact<(U, OffsetContext)>, U:Context> Interact<U> for Item<T, U> {
    fn mouse_moved(&mut self, input_state:&InputState, state:U::State<'_>) {
        self.inner.mouse_moved(input_state, (state, self.position));
    }
}

impl<'a, T:Draw<(U, OffsetContext)>, U:Context> From<T> for Item<T, U> {
    fn from(value: T) -> Self {
        Item { position: Vec2::ZERO, inner: value, _context: PhantomData }
    }
}

impl<'a, T:Draw<(U, OffsetContext)>, U:Context> Deref for Item<T, U> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<'a, T:Draw<(U, OffsetContext)>, U:Context> DerefMut for Item<T, U> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl<T:Draw<(U, OffsetContext)>, U:Context> Positionable<U> for Item<T, U> {
    fn set_origin(&mut self, to:Vec2, renderer:&mut Renderer) -> Contexted<Rect, U> {
        let rect = self.inner.get_rect(renderer);
        let offset = rect.as_ref().origin().to_vec2();
        self.position = to - offset;
        rect.out(self.position)
    }
}

