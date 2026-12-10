use std::{marker::PhantomData, ops::{Deref, DerefMut}};

use vello::kurbo::{Point, Rect, Size};

use crate::{input::InputState, render::Renderer, space::{Context, Contexted, anchor::AnchorPoint, offset::OffsetContext}, ui::{Draw, Interact, layout::{Item, items::Positionable}}, util::ComponentWise};

pub struct Anchor<T:Draw<(U, OffsetContext)>, U:Context, V:AnchorPoint> {
    inner: Item<T, U>,
    position: Contexted<Point, U>,
    _point: PhantomData<V>,
}

impl<T:Draw<(U, OffsetContext)>, U:Context, V:AnchorPoint> Anchor<T, U, V> {
    pub fn new(value: T, position:Contexted<Point, U>) -> Self {
        Anchor { inner: value.into(), position, _point: PhantomData }
    }
}

impl<T:Draw<(U, OffsetContext)>, U:Context, V:AnchorPoint> Draw<U> for Anchor<T, U, V> {
    fn draw(&mut self, renderer:&mut Renderer, state:U::State<'_>) {
        let size = self.inner.deref_mut().get_rect(renderer).map_or(Size::ZERO, |r| r.as_ref().size());
        self.inner.set_origin(self.position.to_inner().to_vec2()-size.to_vec2().mul(V::POSITION.to_inner()), renderer);
        self.inner.draw(renderer, state);
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, U>> {
        self.inner.get_rect(renderer)
    }
}

impl<T:Interact<(U, OffsetContext)>, U:Context, V:AnchorPoint> Interact<U> for Anchor<T, U, V> {
    fn mouse_moved(&mut self, input_state:&InputState, state:U::State<'_>) {
        self.inner.mouse_moved(input_state, state);
    }
}


impl<T:Draw<(U, OffsetContext)>, U:Context, V:AnchorPoint> Deref for Anchor<T, U, V> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<T:Draw<(U, OffsetContext)>, U:Context, V:AnchorPoint> DerefMut for Anchor<T, U, V> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

