use vello::kurbo::{Affine, Vec2};

use crate::space::{Context, Contexted};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct OffsetContext;

impl Context for OffsetContext {
    type State<'a> = Vec2;
    fn transform_from<'a>(state:Self::State<'a>) -> vello::kurbo::Affine {
        Affine::translate(state)
    }
}

#[allow(unused)]
pub type Offset<T> = Contexted<T, OffsetContext>;

