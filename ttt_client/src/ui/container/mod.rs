use vello::kurbo::{Point, Rect, Size, Vec2};

use crate::{input::InputState, render::Renderer, space::{Context, Contexted, Space}, ui::{Draw, DrawOffset, FlowDirection, HasContext, Interact, layout::{Item, Positionable}}};

macro_rules! container {
    ($ty:ident<$lifetime:lifetime, $context:ty>) => {
        crate::ui::container::Container<$ty<$lifetime, ($context, crate::space::offset::OffsetContext)>>
    };
    ($ty:ident<$ty2:ident<$context:ty>>) => {
        crate::ui::container::Container<$ty<$ty2<($context, crate::space::offset::OffsetContext)>>>
    };
    ($ty:ident<$context:ty>) => {
        crate::ui::container::Container<$ty<($context, crate::space::offset::OffsetContext)>>
    };
}
pub(crate) use container;

pub struct Container<T:DrawOffset> {
    items: Vec<Item<T>>,
    position: Contexted<Point, T::InnerCtx>,
    flow: FlowDirection,
    spacing: f64,
}

pub struct NewContainerArgs<T:DrawOffset> {
    pub items: Vec<Item<T>>,
    pub position: Contexted<Point, T::InnerCtx>,
    pub flow: FlowDirection,
    pub spacing: f64,
}

impl<T:DrawOffset> HasContext for Container<T> {
    type Ctx = T::InnerCtx;
}

impl<T:DrawOffset> Draw for Container<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:<Self::Ctx as Context>::State<'_>) {
        self.update_positioning(renderer);
        for item in &mut self.items {
            item.draw(renderer, state);
        }
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, Self::Ctx>> {
        self.update_positioning(renderer)
    }
}

impl<T:DrawOffset+Interact> Interact for Container<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:<Self::Ctx as Context>::State<'_>) {
        for item in &mut self.items {
            item.mouse_moved(input_state, state);
        }
    }
}

impl<T:DrawOffset> Container<T> {
    pub fn preset(flow:FlowDirection, spacing:f64) -> Self {
        Self::new(NewContainerArgs { items: vec![], position: Point::ZERO.wrapped(), flow, spacing })
    }

    pub fn new(args:NewContainerArgs<T>) -> Self {
        let NewContainerArgs { items, position, flow, spacing } = args;
        Container { items, position, flow, spacing }
    }

    fn update_positioning(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, T::InnerCtx>> {
        let mut offset = self.position;
        let mut rect = Contexted::from_origin_size(offset, Size::ZERO.wrapped());
        for item in &mut self.items {
            item.set_origin(offset.to_inner().to_vec2(), renderer);
            let spacing = match item.get_rect(renderer) {
                Some(item_rect) => {
                    rect = rect.union(item_rect);
                    match self.flow {
                        FlowDirection::Vertical => item_rect.as_ref().height(),
                        FlowDirection::Horizontal => item_rect.as_ref().width()
                    }
                },
                None => 0.,
            };
            match self.flow {
                FlowDirection::Vertical => offset.as_mut().y += spacing + self.spacing,
                FlowDirection::Horizontal => offset.as_mut().x += spacing + self.spacing,
            }
        }
        Some(rect)
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Item<T>> {
        self.into_iter()
    }

    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, Item<T>> {
        self.into_iter()
    }
}

impl<T:DrawOffset> AsRef<Vec<Item<T>>> for Container<T> {
    fn as_ref(&self) -> &Vec<Item<T>> {
        &self.items
    }
}

impl<T:DrawOffset> AsMut<Vec<Item<T>>> for Container<T> {
    fn as_mut(&mut self) -> &mut Vec<Item<T>> {
        &mut self.items
    }
}

impl<T:DrawOffset> Positionable for Container<T> {
    fn set_origin(&mut self, to:Vec2, renderer:&mut Renderer) -> Option<Contexted<Rect, Self::Ctx>> {
        let rect = self.get_rect(renderer);
        if let Some(rect) = rect {
            let offset = rect.as_ref().origin().to_vec2();
            self.position += (to - offset).wrapped();
            Some(rect)
        } else { None }
    }
}

impl<'a, T:DrawOffset> IntoIterator for &'a mut Container<T> {
    type Item = &'a mut Item<T>;
    type IntoIter = std::slice::IterMut<'a, Item<T>>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter_mut()
    }
}

impl<'a, T:DrawOffset> IntoIterator for &'a Container<T> {
    type Item = &'a Item<T>;
    type IntoIter = std::slice::Iter<'a, Item<T>>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<T:DrawOffset> IntoIterator for Container<T> {
    type Item = Item<T>;
    type IntoIter = std::vec::IntoIter<Item<T>>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

