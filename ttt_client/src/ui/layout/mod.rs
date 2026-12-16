use std::ops::{Deref, DerefMut};
use either::Either::{self, Left, Right};
use vello::kurbo::{Point, Rect, Size, Vec2};

use crate::{input::InputState, render::Renderer, space::{Context, Contexted, Space}, ui::{Draw, FlowDirection, HasContext, Interact} };

mod items;
pub use items::{Item, Positionable};
pub mod anchor;

macro_rules! item {
    ($ty:ident<$lifetime:lifetime, $context:ty>) => {
        crate::ui::layout::Item<$ty<$lifetime, ($context, crate::space::offset::OffsetContext)>>
    };
    ($ty:ident<$ty2:ident<$context:ty>>) => {
        crate::ui::layout::Item<$ty<$ty2<($context, crate::space::offset::OffsetContext)>>>
    };
    ($ty:ident<$context:ty>) => {
        crate::ui::layout::Item<$ty<($context, crate::space::offset::OffsetContext)>>
    };
}
pub(crate) use item;

pub type Interacts<T> = Vec<Box<dyn Fn(&mut T)->&mut dyn Interact<Ctx=<T as HasContext>::Ctx>>>;

// needed because of closure inference failure
pub fn infer<T: HasContext, F: Fn(&mut T) -> &mut dyn Interact<Ctx=<T as HasContext>::Ctx>>(f: F) -> F {
    f
}

pub struct Layout<T:HasContext> {
    items: T,
    position: Contexted<Point, T::Ctx>,
    inner: Container<T>,
    interacts: Interacts<T>,
}

impl<T:HasContext> Layout<T> {
    pub fn new(items:T, position:Contexted<Point, T::Ctx>, inner:Container<T>, interacts:Interacts<T>) -> Self {
        Layout { items, position, inner, interacts }
    }
}

pub enum LayoutPart<T:HasContext> {
    Item(fn(&mut T) -> &mut dyn Positionable<Ctx=T::Ctx>), // we cant make use of recursive offsetcontexts because, like, everything at a different layer would need to have a different offsetcontext here
    Container(Container<T>),
    Space(f64),
}

pub struct Container<T:HasContext> {
    flow: FlowDirection,
    spacing: f64,
    contents: Vec<LayoutPart<T>>,
    rect: Option<Contexted<Rect, T::Ctx>>,
    minimum_size: Contexted<Size, T::Ctx>,
}

impl<T:HasContext> Container<T> {
    pub fn new(flow:FlowDirection, spacing:f64, contents:Vec<LayoutPart<T>>, minimum_size:Contexted<Size, T::Ctx>) -> Self {
        Container {
            flow, spacing, contents, rect: None, minimum_size
        }
    }
}

impl<T:HasContext> LayoutPart<T> {
    fn update_positioning(&mut self, items:&mut T, renderer:&mut Renderer, offset:Vec2) -> Either<Option<Contexted<Rect, T::Ctx>>, f64> {
        match self {
            LayoutPart::Item(reference) => {
                Left((reference)(items).set_origin(offset, renderer))
            },
            LayoutPart::Container(container) => Left(container.update_positioning(items, renderer, offset)),
            LayoutPart::Space(space) => Right(*space),
        }
    }

    fn draw(&mut self, items:&mut T, renderer:&mut Renderer, state:<T::Ctx as Context>::State<'_>) {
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

impl<T:HasContext> Container<T> {
    fn update_positioning(&mut self, items:&mut T, renderer:&mut Renderer, mut offset:Vec2) -> Option<Contexted<Rect, T::Ctx>> {
        let mut rect = Contexted::from_origin_size(offset.to_point().wrapped(), self.minimum_size);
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

    fn draw(&mut self, items:&mut T, renderer:&mut Renderer, state:<T::Ctx as Context>::State<'_>) {
        for part in &mut self.contents {
            part.draw(items, renderer, state);
        }
        /*
        renderer.draw_rect(draw::DrawRectArgs {
            rect: self.rect.unwrap(),
            style: draw::Style { stroke: None, fill: Some(parse_color!("#00ff0022")) }
        }, state);
        */
    }
}

impl<T:HasContext> Deref for Layout<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.items
    }
}

impl<T:HasContext> DerefMut for Layout<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.items
    }
}

impl<T:HasContext> HasContext for Layout<T> {
    type Ctx = T::Ctx;
}

impl<T:HasContext> Draw for Layout<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:<T::Ctx as Context>::State<'_>) {
        self.inner.update_positioning(&mut self.items, renderer, self.position.to_inner().to_vec2());
        self.inner.draw(&mut self.items, renderer, state);
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, T::Ctx>> {
        self.inner.update_positioning(&mut self.items, renderer, self.position.to_inner().to_vec2())
    }
}

impl<T:HasContext> Interact for Layout<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:<T::Ctx as Context>::State<'_>) {
        for interact in &self.interacts {
            (interact)(&mut self.items).mouse_moved(input_state, state);
        }
    }
}

