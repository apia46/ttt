use std::{marker::PhantomData, ops::{Deref, DerefMut}};

use vello::kurbo::{Rect, Vec2};

use crate::{input::InputState, render::Renderer, space::{Context, Contexted, offset::OffsetContext}};

pub trait Positioned<T:Context> {
    fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>);
    fn get_rect(&mut self, renderer:&mut Renderer) -> Contexted<Rect, T>;
}

pub trait Interact<T:Context> : Positioned<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:T::State<'_>);
}

pub struct Item<T:Positioned<(U, OffsetContext)>, U:Context> {
    position: Vec2,
    inner: T,
    _context: PhantomData<U>,
}

pub trait ItemsHolder<T:Context> {
    fn interacts(&mut self) -> impl IntoIterator<Item=&mut dyn Interact<T>>;
}

pub trait Positionable<T:Context> : Positioned<T> {
    fn set_origin(&mut self, to:Vec2, renderer:&mut Renderer) -> Contexted<Rect, T>;
}

impl<T:Positioned<(U, OffsetContext)>, U:Context> Positioned<U> for Item<T, U> {
    fn draw(&mut self, renderer:&mut Renderer, state:U::State<'_>) {
        self.inner.draw(renderer, (state, self.position));
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Contexted<Rect, U> {
        self.inner.get_rect(renderer).out(self.position)
    }
}

impl<T:Positioned<(U, OffsetContext)> + Interact<(U, OffsetContext)>, U:Context> Interact<U> for Item<T, U> {
    fn mouse_moved(&mut self, input_state:&InputState, state:U::State<'_>) {
        self.inner.mouse_moved(input_state, (state, self.position));
    }
}

impl<'a, T:Positioned<(U, OffsetContext)>, U:Context> From<T> for Item<T, U> {
    fn from(value: T) -> Self {
        Item { position: Vec2::ZERO, inner: value, _context: PhantomData }
    }
}

impl<'a, T:Positioned<(U, OffsetContext)>, U:Context> Deref for Item<T, U> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<'a, T:Positioned<(U, OffsetContext)>, U:Context> DerefMut for Item<T, U> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl<T:Positioned<(U, OffsetContext)>, U:Context> Positionable<U> for Item<T, U> {
    fn set_origin(&mut self, to:Vec2, renderer:&mut Renderer) -> Contexted<Rect, U> {
        let rect = self.inner.get_rect(renderer);
        let offset = rect.as_ref().origin().to_vec2();
        self.position = to - offset;
        rect.out(self.position)
    }
}

