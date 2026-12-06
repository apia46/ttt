use std::ops::{Deref, DerefMut};
use macros::parse_color;
use vello::kurbo::{Rect, Vec2};

use crate::{input::InputState, render::{Renderer, draw}, space::{Context, Contexted, Space}, ui::{Draw, Interact, layout::items::Positionable} };

mod items;
pub use items::{Item, ItemsHolder};

macro_rules! item {
    ($ty:ident<$lifetime:lifetime, $context:ty>) => {
        crate::ui::layout::Item<$ty<$lifetime, ($context, crate::space::offset::OffsetContext)>, $context>
    };
    ($ty:ident<$context:ty>) => {
        crate::ui::layout::Item<$ty<($context, crate::space::offset::OffsetContext)>, $context>
    };
}
pub(crate) use item;

macro_rules! layout_container {
    ($flow:expr, $itemsty:ident, $gen:ident, $spacing:expr, $($contents:tt)*) => {
        crate::ui::layout::Container::new(
            $flow, $spacing,
            { let mut v = vec![]; crate::ui::layout::layout_recurse!($itemsty, $gen, v, $($contents)*); v },
        )
    };
}
pub(crate) use layout_container;

macro_rules! layout_recurse {
    ($itemsty:ident, $gen:ident, $v:ident,) => {};
    ($itemsty:ident, $gen:ident, $v:ident, #vert($spacing:expr) { $($contents:tt)* }, $($tail:tt)*) => {
        $v.push(crate::ui::layout::LayoutPart::Container(
            crate::ui::layout::layout_container!(crate::ui::layout::FlowDirection::Vertical, $itemsty, $gen, $spacing, $($contents)*))
        );
        crate::ui::layout::layout_recurse!($itemsty, $gen, $v, $($tail)*)
    };
    ($itemsty:ident, $gen:ident, $v:ident, #horiz($spacing:expr) { $($contents:tt)* }, $($tail:tt)*) => {
        $v.push(crate::ui::layout::LayoutPart::Container(
            crate::ui::layout::layout_container!(crate::ui::layout::FlowDirection::Horizontal, $itemsty, $gen, $spacing, $($contents)*))
        );
        crate::ui::layout::layout_recurse!($itemsty, $gen, $v, $($tail)*)
    };
    ($itemsty:ident, $gen:ident, $v:ident, $($name:ident).*, $($tail:tt)*) => {
        $v.push(crate::ui::layout::LayoutPart::Item(|h: &mut $itemsty<$gen>| &mut h$(.$name)*));
        crate::ui::layout::layout_recurse!($itemsty, $gen, $v, $($tail)*)
    };
}
pub(crate) use layout_recurse;

macro_rules! make_layout {
    ($items:ident : $itemsty:ident<$gen:ident>, #vert($spacing:expr) { $($contents:tt)* }) => {
        crate::ui::layout::Layout::new(
            $items,
            crate::ui::layout::layout_container!(crate::ui::layout::FlowDirection::Vertical, $itemsty, $gen, $spacing, $($contents)*),
        )
    };
    ($items:ident : $itemsty:ident<$gen:ident>, #horiz($spacing:expr) { $($contents:tt)* }) => {
        crate::ui::layout::Layout::new(
            $items,
            crate::ui::layout::layout_container!(crate::ui::layout::FlowDirection::Horizontal, $itemsty, $gen, $spacing, $($contents)*),
        )
    };
}
pub(crate) use make_layout;

macro_rules! interact {
    (&mut $($name:ident).*) => {
        &mut $($name).* as &mut dyn crate::ui::Interact<T>
    };
}
pub(crate) use interact;

pub struct Layout<T:ItemsHolder<U>, U:Context> {
    items: T,
    inner: Container<T, U>,
}

impl<T:ItemsHolder<U>, U:Context> Layout<T, U> {
    pub fn new(items:T, inner: Container<T, U>) -> Self {
        Layout { items, inner }
    }
}

pub enum LayoutPart<T:ItemsHolder<U>, U:Context> {
    Item(fn(&mut T) -> &mut dyn Positionable<U>), // we cant make use of recursive offsetcontexts because, like, everything at a different layer would need to have a different offsetcontext here
    Container(Container<T, U>),
}

#[allow(unused)]
pub enum FlowDirection { Vertical, Horizontal }

pub struct Container<T:ItemsHolder<U>, U:Context> {
    flow: FlowDirection,
    spacing: f64,
    contents: Vec<LayoutPart<T, U>>,
    rect: Option<Contexted<Rect, U>>,
}

impl<T:ItemsHolder<U>, U:Context> Container<T, U> {
    pub fn new(flow:FlowDirection, spacing:f64, contents:Vec<LayoutPart<T, U>>) -> Self {
        Container {
            flow, spacing, contents, rect: None
        }
    }
}

impl<T:ItemsHolder<U>, U:Context> LayoutPart<T, U> {
    fn update_positioning(&mut self, items:&mut T, renderer:&mut Renderer, offset:Vec2) -> Contexted<Rect, U> {
        match self {
            LayoutPart::Item(reference) => {
                (reference)(items).set_origin(offset, renderer)
            },
            LayoutPart::Container(container) => container.update_positioning(items, renderer, offset),
        }
    }

    fn draw(&mut self, items:&mut T, renderer:&mut Renderer, state:U::State<'_>) {
        match self {
            LayoutPart::Item(reference) => {
                let item = (reference)(items);
                item.draw(renderer, state);
                let rect = item.get_rect(renderer);
                renderer.draw_rect(draw::DrawRectArgs {
                    rect,
                    style: draw::Style { stroke: None, fill: Some(parse_color!("#ff000044")) }
                }, state);
            },
            LayoutPart::Container(container) => container.draw(items, renderer, state),
        }
    }
}

impl<T:ItemsHolder<U>, U:Context> Container<T, U> {
    fn update_positioning(&mut self, items:&mut T, renderer:&mut Renderer, mut offset:Vec2) -> Contexted<Rect, U> {
        let mut rect = Rect::ZERO.wrapped();
        for part in &mut self.contents {
            let part_rect = part.update_positioning(items, renderer, offset);
            match self.flow {
                FlowDirection::Vertical => offset.y += part_rect.as_ref().height() + self.spacing,
                FlowDirection::Horizontal => offset.x += part_rect.as_ref().width() + self.spacing,
            }
            rect = rect.union(part_rect);
        }
        self.rect = Some(rect);
        rect
    }

    fn draw(&mut self, items:&mut T, renderer:&mut Renderer, state:U::State<'_>) {
        for part in &mut self.contents {
            part.draw(items, renderer, state);
        }
        renderer.draw_rect(draw::DrawRectArgs {
            rect: self.rect.unwrap(),
            style: draw::Style { stroke: None, fill: Some(parse_color!("#00ff0022")) }
        }, state);
    }
}

impl<T:ItemsHolder<U>, U:Context> Deref for Layout<T, U> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.items
    }
}

impl<T:ItemsHolder<U>, U:Context> DerefMut for Layout<T, U> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.items
    }
}

impl<T:ItemsHolder<U>+Default, U:Context> Draw<U> for Layout<T, U> {
    fn draw(&mut self, renderer:&mut Renderer, state:U::State<'_>) {
        self.inner.update_positioning(&mut self.items, renderer, Vec2::ZERO);
        self.inner.draw(&mut self.items, renderer, state);
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Contexted<Rect, U> {
        self.inner.update_positioning(&mut self.items, renderer, Vec2::ZERO)
    }
}

impl<T:ItemsHolder<U>+Default, U:Context> Interact<U> for Layout<T, U> {
    fn mouse_moved(&mut self, input_state:&InputState, state:U::State<'_>) {
        for interact in self.interacts() {
            interact.mouse_moved(input_state, state);
        }
    }
}

