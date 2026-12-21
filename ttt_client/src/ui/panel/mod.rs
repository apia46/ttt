use vello::{kurbo::{Point, Rect, Vec2}, peniko::Color};

use crate::{render::{Renderer, draw}, space::{Context, Contexted, Space}, ui::{self, Draw, DrawOffset, HasContext, layout::{Item, Positionable}}};

macro_rules! panel {
    ($ty:ident<$lifetime:lifetime, $context:ty>) => {
        crate::ui::panel::Panel<$ty<$lifetime, ($context, crate::space::offset::OffsetContext)>>
    };
    ($ty:ident<$ty2:ident<$context:ty>>) => {
        crate::ui::panel::Panel<$ty<$ty2<($context, crate::space::offset::OffsetContext)>>>
    };
    ($ty:ident<$context:ty>) => {
        crate::ui::panel::Panel<$ty<($context, crate::space::offset::OffsetContext)>>
    };
}
pub(crate) use panel;

pub struct Panel<T:DrawOffset> {
    pub inner: Item<T>,
    position: Contexted<Point, T::InnerCtx>,
    pub style: Style,
    pub padding: Contexted<Vec2, T::InnerCtx>,
}

pub struct NewPanelArgs<T:DrawOffset> {
    pub inner: T,
    pub position: Contexted<Point, T::InnerCtx>,
    pub style: Style,
    pub padding: Contexted<Vec2, T::InnerCtx>,
}

impl<T:DrawOffset> HasContext for Panel<T> {
    type Ctx = T::InnerCtx;
}

#[derive(Debug)]
pub struct Style {
    pub fill_color: Color,
    pub border_color: Color,
}

impl From<ui::Style> for Style {
    fn from(value: ui::Style) -> Self {
        let ui::Style { fill_color, border_color, .. } = value;
        Style { fill_color, border_color }
    }
}

impl<T:DrawOffset> Draw for Panel<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:<Self::Ctx as Context>::State<'_>) {
        if let Some(rect) = self.get_rect(renderer) {
            renderer.draw_rect(draw::DrawRectArgs { rect, style: draw::Style { stroke: Some((4., self.style.border_color)), fill: Some(self.style.fill_color) } }, state);
        }
        self.inner.draw(renderer, state);
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, Self::Ctx>> {
        self.update_positioning(renderer)
    }
}

impl<T:DrawOffset> Panel<T> {
    pub fn new(args:NewPanelArgs<T>) -> Self {
        let NewPanelArgs { inner, position, style, padding } = args;
        Panel { inner: inner.into(), position, style, padding }
    }

    fn update_positioning(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, T::InnerCtx>> {
        self.inner.set_origin((self.position + self.padding).to_inner().to_vec2(), renderer);
        self.inner.get_rect(renderer).map(|r| r.map(|r| r.inflate(self.padding.to_inner().x, self.padding.to_inner().y)))
    }
}

impl<T:DrawOffset> Positionable for Panel<T> {
    fn set_origin(&mut self, to:Vec2, renderer:&mut Renderer) -> Option<Contexted<Rect, Self::Ctx>> {
        let rect = self.get_rect(renderer);
        if let Some(rect) = rect {
            let offset = rect.as_ref().origin().to_vec2();
            self.position += (to - offset).wrapped();
            Some(rect)
        } else { None }
    }
}

