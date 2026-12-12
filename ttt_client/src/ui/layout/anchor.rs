use std::{marker::PhantomData, ops::{Deref, DerefMut}};

use vello::kurbo::{Point, Rect, Size};

use crate::{input::InputState, render::Renderer, space::{Context, Contexted, anchor::AnchorPoint}, ui::{Draw, DrawOffset, HasContext, Interact, layout::{Item, items::Positionable}}, util::ComponentWise};

pub struct Anchor<T:DrawOffset, U:AnchorPoint> {
    inner: Item<T>,
    position: Contexted<Point, T::InnerCtx>,
    _point: PhantomData<U>,
}

impl<T:DrawOffset, U:AnchorPoint> Anchor<T, U> {
    pub fn new(value: T, position:Contexted<Point, T::InnerCtx>) -> Self {
        Anchor { inner: value.into(), position, _point: PhantomData }
    }
}

impl<T:DrawOffset, U:AnchorPoint> HasContext for Anchor<T, U> {
    type Ctx = T::InnerCtx;
}

impl<T:DrawOffset, U:AnchorPoint> Draw for Anchor<T, U> {
    fn draw(&mut self, renderer:&mut Renderer, state:<Self::Ctx as Context>::State<'_>) {
        let size = self.inner.deref_mut().get_rect(renderer).map_or(Size::ZERO, |r| r.as_ref().size());
        self.inner.set_origin(self.position.to_inner().to_vec2()-size.to_vec2().mul(U::POSITION.to_inner()), renderer);
        self.inner.draw(renderer, state);
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, Self::Ctx>> {
        self.inner.get_rect(renderer)
    }
}

impl<T:DrawOffset+Interact, U:AnchorPoint> Interact for Anchor<T, U> {
    fn mouse_moved(&mut self, input_state:&InputState, state:<T::InnerCtx as Context>::State<'_>) {
        self.inner.mouse_moved(input_state, state);
    }
}


impl<T:DrawOffset, U:AnchorPoint> Deref for Anchor<T, U> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<T:DrawOffset, U:AnchorPoint> DerefMut for Anchor<T, U> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

