use serde::{Deserialize, Serialize};
use vello::kurbo::Vec2;

use crate::{board::{Direction, LayerContent, LayerState}, space::{Space, World}};

// from big layers down to small layers
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Position(pub(super) Box<[Direction]>);

#[derive(Clone, Copy, Debug)]
pub enum PositionSpecificity { TooShallow, JustRight, TooDeep }

impl Position {
    /// returns a vec of directions, and then the resulting layer from that direction,
    /// so if its like [(d1, l1), (d2, l2)], then board[d1] = l1; l1[d2] = l2
    #[must_use]
    pub fn get_stack_checked<'a>(&self, board:&'a LayerState) -> (Vec<(Direction, &'a LayerState)>, PositionSpecificity) {
        let pos = &self.0;
        let mut stack = vec![];
        let mut layer_curr = board;
        let mut pos_index = 0;
        loop {
            if let Some(LayerContent { further, .. }) = &layer_curr.content {
                let Some(direction) = pos.get(pos_index).copied() else { return (stack, PositionSpecificity::TooShallow) };
                layer_curr = &further[direction];
                stack.push((direction, layer_curr));
                pos_index += 1;
            } else { break }
        }
        // too shallow
        if pos_index != pos.len() { (stack, PositionSpecificity::TooDeep) }
        else { (stack, PositionSpecificity::JustRight) }
    }

    #[must_use]
    pub fn get_stack<'a>(&self, board:&'a LayerState) -> Vec<(Direction, &'a LayerState)> {
        let (stack, specificity) = self.get_stack_checked(board);
        if matches!(specificity, PositionSpecificity::TooDeep) { panic!() }
        stack
    }

    #[must_use]
    pub fn get_layer_checked<'a>(&self, board:&'a LayerState, require_visible:bool) -> (&'a LayerState, PositionSpecificity) {
        let pos = &self.0;
        let mut layer_curr = board;
        for direction in pos.iter().copied() {
            if let Some(LayerContent { ref further, .. }) = layer_curr.content {
                layer_curr = &further[direction];
            } else { return (layer_curr, PositionSpecificity::TooDeep) }
        }
        if let Some(LayerContent { expanded, .. }) = layer_curr.content  && ((!require_visible) || expanded) { (layer_curr, PositionSpecificity::TooShallow) }
        else { (layer_curr, PositionSpecificity::JustRight) }
    }

    #[must_use]
    pub fn get_layer<'a>(&self, board:&'a LayerState, require_visible:bool) -> &'a LayerState {
        let (layer, specificity) = self.get_layer_checked(board, require_visible);
        if matches!(specificity, PositionSpecificity::TooDeep) { panic!() }
        layer
    }

    #[must_use]
    pub fn get_layer_mut_checked<'a>(&self, board:&'a mut LayerState, require_visible:bool) -> (&'a mut LayerState, PositionSpecificity) {
        let pos = &self.0;
        let mut layer_curr = board;
        for direction in pos.iter().copied() {
            if let Some(LayerContent { ref mut further, .. }) = layer_curr.content {
                layer_curr = &mut further[direction];
            } else { return (layer_curr, PositionSpecificity::TooDeep) }
        }
        if let Some(LayerContent { expanded, .. }) = layer_curr.content && ((!require_visible) || expanded) { (layer_curr, PositionSpecificity::TooShallow) }
        else { (layer_curr, PositionSpecificity::JustRight) }
    }

    #[must_use]
    pub fn get_layer_mut<'a>(&self, board:&'a mut LayerState, require_visible:bool) -> &'a mut LayerState {
        let (layer, specificity) = self.get_layer_mut_checked(board, require_visible);
        if matches!(specificity, PositionSpecificity::TooDeep) { panic!() }
        layer
    }

    #[must_use]
    pub fn matches_at(&self, check:Direction, index:usize) -> bool {
        self.0.get(index).is_some_and(|d| *d == check)
    }

    #[must_use]
    pub fn depth(&self) -> usize {
        self.0.len()
    }

    /// scaled such that it is from 0 to 1
    #[must_use]
    pub fn from_vec2_visible(mut vec2: World<Vec2>, board:&LayerState) -> Option<Position> {
        if vec2.as_inner().x < 0. || vec2.as_inner().x >= 1. || vec2.as_inner().y < 0. || vec2.as_inner().y >= 1. {
            return None;
        }

        const F13:f64 = 1./3.;
        const F23:f64 = 2./3.;

        let mut pos:Vec<Direction> = vec![];
        let mut layer = board;
        loop {
            let Some(LayerContent { expanded: true, further }) = &layer.content else { break };
            let dir = match (vec2.as_inner().x, vec2.as_inner().y) {
                (..F13, ..F13) => Direction::TL,
                (F13..F23, ..F13) => Direction::TM,
                (F23.., ..F13) => Direction::TR,
                (..F13, F13..F23) => Direction::ML,
                (F13..F23, F13..F23) => Direction::MM,
                (F23.., F13..F23) => Direction::MR,
                (..F13, F23..) => Direction::BL,
                (F13..F23, F23..) => Direction::BM,
                (F23.., F23..) => Direction::BR,
                _ => return None,
            };
            pos.push(dir);
            vec2 *= 3.;
            vec2 -= dir * 1. + Vec2::new(1., 1.).wrapped();
            layer = &further[dir];
        }
        Some(Position(pos.into()))
    }

    #[must_use]
    pub fn out_one(&self) -> Option<Position> {
        if self.0.len() == 0 { return None }
        Some(Position(self.0[..self.0.len() - 1].iter().copied().collect()))
    }

    #[must_use]
    pub fn without(&self, index:usize) -> Option<Position> {
        if self.0.len() == 0 { return None }
        Some(Position(self.0[..index].iter().chain(&self.0[index+1..]).copied().collect()))
    }

    #[must_use]
    pub fn within(&self, other:&Position) -> bool {
        if self.0.len() < other.0.len() { return false }
        self.0.iter().zip(other.0.iter()).all(|(this, that)| *this == *that)
    }
}

impl From<Vec<Direction>> for Position {
    fn from(value: Vec<Direction>) -> Self {
        Position(value.into())
    }
}

