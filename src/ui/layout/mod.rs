use std::ops::{Deref, DerefMut};
use either::Either::{self, Left, Right};
use macros::parse_color;
use vello::kurbo::{Point, Rect, Size, Vec2};

use crate::{input::InputState, render::{Renderer, draw}, space::{Context, Contexted, Space}, ui::{Draw, Interact, layout::items::Positionable} };

mod items;
pub use items::Item;

macro_rules! item {
    ($ty:ident<$lifetime:lifetime, $context:ty>) => {
        crate::ui::layout::Item<$ty<$lifetime, ($context, crate::space::offset::OffsetContext)>, $context>
    };
    ($ty:ident<$ty2:ident<$context:ty>>) => {
        crate::ui::layout::Item<$ty<$ty2<($context, crate::space::offset::OffsetContext)>>, $context>
    };
    ($ty:ident<$context:ty>) => {
        crate::ui::layout::Item<$ty<($context, crate::space::offset::OffsetContext)>, $context>
    };
}
pub(crate) use item;

macro_rules! layout_recurse {
    ($itemsty:ident, $gen:ident, $i:ident, $v:ident,) => {};
    ($itemsty:ident, $gen:ident, $i:ident, $v:ident, #vert($spacing:expr) { $($contents:tt)* }, $($tail:tt)*) => {
        $v.push(crate::ui::layout::LayoutPart::Container(
            crate::ui::layout::layout_container!(crate::ui::layout::FlowDirection::Vertical, $itemsty, $gen, $i, $spacing, $($contents)*))
        );
        crate::ui::layout::layout_recurse!($itemsty, $gen, $v, $($tail)*)
    };
    ($itemsty:ident, $gen:ident, $i:ident, $v:ident, #horiz($spacing:expr) { $($contents:tt)* }, $($tail:tt)*) => {
        $v.push(crate::ui::layout::LayoutPart::Container(
            crate::ui::layout::layout_container!(crate::ui::layout::FlowDirection::Horizontal, $itemsty, $gen, $i, $spacing, $($contents)*))
        );
        crate::ui::layout::layout_recurse!($itemsty, $gen, $i, $v, $($tail)*)
    };
    ($itemsty:ident, $gen:ident, $i:ident, $v:ident, #space($spacing:expr), $($tail:tt)*) => {
        $v.push(crate::ui::layout::LayoutPart::Space($spacing));
        crate::ui::layout::layout_recurse!($itemsty, $gen, $i, $v, $($tail)*)
    };
    ($itemsty:ident, $gen:ident, $i:ident, $v:ident, $($name:ident).* : Interact, $($tail:tt)*) => {
        {
            fn temp<TEMP:crate::space::Context>(h:&mut $itemsty<TEMP>) -> &mut dyn crate::ui::Interact<TEMP> { &mut h$(.$name)* as _ }
            $i.push(Box::from(temp) as _);
        }
        $v.push(crate::ui::layout::LayoutPart::Item(|h: &mut $itemsty<$gen>| &mut h$(.$name)*));
        crate::ui::layout::layout_recurse!($itemsty, $gen, $i, $v, $($tail)*)
    };
    ($itemsty:ident, $gen:ident, $i:ident, $v:ident, $($name:ident).*, $($tail:tt)*) => {
        $v.push(crate::ui::layout::LayoutPart::Item(|h: &mut $itemsty<$gen>| &mut h$(.$name)*));
        crate::ui::layout::layout_recurse!($itemsty, $gen, $i, $v, $($tail)*)
    };
}
pub(crate) use layout_recurse;

macro_rules! layout_container {
    ($flow:expr, $itemsty:ident, $gen:ident, $i:ident, $spacing:expr, $($contents:tt)*) => {
        crate::ui::layout::Container::new(
            $flow, $spacing,
            { let mut v = vec![]; crate::ui::layout::layout_recurse!($itemsty, $gen, $i, v, $($contents)*); v },
        )
    };
    ($itemsty:ident, $gen:ident, $i:ident, #vert($spacing:expr) { $($contents:tt)* }) => {
        crate::ui::layout::layout_container!(crate::ui::layout::FlowDirection::Vertical, $itemsty, $gen, $i, $spacing, $($contents)*)
    };
    ($itemsty:ident, $gen:ident, $i:ident, #horiz($spacing:expr) { $($contents:tt)* }) => {
        crate::ui::layout::layout_container!(crate::ui::layout::FlowDirection::Horizontal, $itemsty, $gen, $i, $spacing, $($contents)*)
    };
}
pub(crate) use layout_container;

macro_rules! make_layout {
    ($items:ident : $itemsty:ident<$gen:ident>, $position:expr, $($container:tt)*) => {
        #[allow(unused)] {
            let mut i = vec![];
            let inner = crate::ui::layout::layout_container!($itemsty, $gen, i, $($container)*);
            crate::ui::layout::Layout::new(
                $items,
                $position,
                inner, i,
            )
        }
    };
}
pub(crate) use make_layout;

pub type Interacts<T, U> = Vec<Box<dyn for<'a> Fn(&'a mut T)->&'a mut dyn Interact<U>>>;

pub struct Layout<T, U:Context> {
    items: T,
    position: Contexted<Point, U>,
    inner: Container<T, U>,
    interacts: Interacts<T, U>,
}

impl<T, U:Context> Layout<T, U> {
    pub fn new(items:T, position:Contexted<Point, U>, inner:Container<T, U>, interacts:Interacts<T, U>) -> Self {
        Layout { items, position, inner, interacts }
    }
}

pub enum LayoutPart<T, U:Context> {
    Item(fn(&mut T) -> &mut dyn Positionable<U>), // we cant make use of recursive offsetcontexts because, like, everything at a different layer would need to have a different offsetcontext here
    Container(Container<T, U>),
    Space(f64),
}

#[allow(unused)]
pub enum FlowDirection { Vertical, Horizontal }

pub struct Container<T, U:Context> {
    flow: FlowDirection,
    spacing: f64,
    contents: Vec<LayoutPart<T, U>>,
    rect: Option<Contexted<Rect, U>>,
}

impl<T, U:Context> Container<T, U> {
    pub fn new(flow:FlowDirection, spacing:f64, contents:Vec<LayoutPart<T, U>>) -> Self {
        Container {
            flow, spacing, contents, rect: None
        }
    }
}

impl<T, U:Context> LayoutPart<T, U> {
    fn update_positioning(&mut self, items:&mut T, renderer:&mut Renderer, offset:Vec2) -> Either<Option<Contexted<Rect, U>>, f64> {
        match self {
            LayoutPart::Item(reference) => {
                Left((reference)(items).set_origin(offset, renderer))
            },
            LayoutPart::Container(container) => Left(container.update_positioning(items, renderer, offset)),
            LayoutPart::Space(space) => Right(*space),
        }
    }

    fn draw(&mut self, items:&mut T, renderer:&mut Renderer, state:U::State<'_>) {
        match self {
            LayoutPart::Item(reference) => {
                let item = (reference)(items);
                item.draw(renderer, state);
                /*
                if let Some(rect) = item.get_rect(renderer) {
                    renderer.draw_rect(draw::DrawRectArgs {
                        rect,
                        style: draw::Style { stroke: None, fill: Some(parse_color!("#ff000044")) }
                    }, state);
                }
                */
            },
            LayoutPart::Container(container) => container.draw(items, renderer, state),
            LayoutPart::Space(_) => {},
        }
    }
}

impl<T, U:Context> Container<T, U> {
    fn update_positioning(&mut self, items:&mut T, renderer:&mut Renderer, mut offset:Vec2) -> Option<Contexted<Rect, U>> {
        let mut rect = Rect::from_origin_size(offset.to_point(), Size::ZERO).wrapped();
        for part in &mut self.contents {
            let part_shape = part.update_positioning(items, renderer, offset);
            let spacing = match part_shape {
                Left(Some(part_rect)) => {
                    rect = rect.union(part_rect);
                    match self.flow {
                        FlowDirection::Vertical => part_rect.as_ref().height(),
                        FlowDirection::Horizontal => part_rect.as_ref().width()
                    }
                },
                Left(None) => 0.,
                Right(space) => space,
            };
            match self.flow {
                FlowDirection::Vertical => offset.y += spacing + self.spacing,
                FlowDirection::Horizontal => offset.x += spacing + self.spacing,
            }
        }
        self.rect = Some(rect);
        Some(rect)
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

impl<T, U:Context> Deref for Layout<T, U> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.items
    }
}

impl<T, U:Context> DerefMut for Layout<T, U> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.items
    }
}

impl<T:Default, U:Context> Draw<U> for Layout<T, U> {
    fn draw(&mut self, renderer:&mut Renderer, state:U::State<'_>) {
        self.inner.update_positioning(&mut self.items, renderer, self.position.to_inner().to_vec2());
        self.inner.draw(&mut self.items, renderer, state);
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, U>> {
        self.inner.update_positioning(&mut self.items, renderer, self.position.to_inner().to_vec2())
    }
}

impl<T:Default, U:Context> Interact<U> for Layout<T, U> {
    fn mouse_moved(&mut self, input_state:&InputState, state:U::State<'_>) {
        for interact in &self.interacts {
            (interact)(&mut self.items).mouse_moved(input_state, state);
        }
    }
}

