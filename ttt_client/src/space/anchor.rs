use std::marker::PhantomData;

use vello::kurbo::{Affine, Vec2};

use crate::{space::{Context, Contexted, Screen}, util::ComponentWise, window::Window};

pub trait AnchorPoint: Copy + PartialEq + std::fmt::Debug + Default + 'static {
    const POSITION:Screen<Vec2>;
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct ScreenAnchorContext<T:AnchorPoint>(PhantomData<T>);

pub type ScreenAnchor<T, U> = Contexted<T, ScreenAnchorContext<U>>;

macro_rules! anchor_point {
    ($name:ident, $position:expr) => {
        #[derive(Clone, Copy, PartialEq, Debug, Default)]
        #[allow(unused)]
        pub struct $name;
        impl AnchorPoint for $name { const POSITION:Screen<Vec2> = Screen::wrap($position); }
    };
}

anchor_point!(TopLeft, Vec2::new(0.0, 0.0));
anchor_point!(TopMiddle, Vec2::new(0.5, 0.0));
anchor_point!(TopRight, Vec2::new(1.0, 0.0));
anchor_point!(MiddleLeft, Vec2::new(0.0, 0.5));
anchor_point!(MiddleMiddle, Vec2::new(0.5, 0.5));
anchor_point!(MiddleRight, Vec2::new(1.0, 0.5));
anchor_point!(BottomLeft, Vec2::new(0.0, 1.0));
anchor_point!(BottomMiddle, Vec2::new(0.5, 1.0));
anchor_point!(BottomRight, Vec2::new(1.0, 1.0));

impl<T:AnchorPoint> Context for ScreenAnchorContext<T> {
    type State<'a> = &'a Window;

    fn transform_from<'a>(state:Self::State<'a>) -> Affine {
        Affine::translate(state.size.mul(T::POSITION).to_inner())
    }
}
