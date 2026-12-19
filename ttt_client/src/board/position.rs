use vello::kurbo::Vec2;
use ttt_core::{Direction, Position, PositionSpecificity};

use crate::{board::{LayerContent, LayerState}, space::{World, Space}};

#[allow(unused)]
pub trait PositionExtend {
    /// returns a vec of directions, and then the resulting layer from that direction,
    /// so if its like [(d1, l1), (d2, l2)], then board[d1] = l1; l1[d2] = l2
    #[must_use]
    fn get_stack_checked<'a>(&self, board:&'a LayerState) -> (Vec<(Direction, &'a LayerState)>, PositionSpecificity);

    #[must_use]
    fn get_stack<'a>(&self, board:&'a LayerState) -> Vec<(Direction, &'a LayerState)>;

    #[must_use]
    fn get_layer_checked<'a>(&self, board:&'a LayerState, require_visible:bool) -> (&'a LayerState, PositionSpecificity);

    #[must_use]
    fn get_layer<'a>(&self, board:&'a LayerState, require_visible:bool) -> &'a LayerState;

    #[must_use]
    fn get_layer_mut_checked<'a>(&self, board:&'a mut LayerState, require_visible:bool) -> (&'a mut LayerState, PositionSpecificity);

    #[must_use]
    fn get_layer_mut<'a>(&self, board:&'a mut LayerState, require_visible:bool) -> &'a mut LayerState;

    /// scaled such that it is from 0 to 1
    #[must_use]
    fn from_vec2_visible(vec2: World<Vec2>, board:&LayerState) -> Option<Position>;
}

impl PositionExtend for Position {
    fn get_stack_checked<'a>(&self, board:&'a LayerState) -> (Vec<(Direction, &'a LayerState)>, PositionSpecificity) {
        let pos = self.as_ref();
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

    fn get_stack<'a>(&self, board:&'a LayerState) -> Vec<(Direction, &'a LayerState)> {
        let (stack, specificity) = self.get_stack_checked(board);
        if matches!(specificity, PositionSpecificity::TooDeep) { panic!() }
        stack
    }

    fn get_layer_checked<'a>(&self, board:&'a LayerState, require_visible:bool) -> (&'a LayerState, PositionSpecificity) {
        let pos = self.as_ref();
        let mut layer_curr = board;
        for direction in pos.iter().copied() {
            if let Some(LayerContent { ref further, .. }) = layer_curr.content {
                layer_curr = &further[direction];
            } else { return (layer_curr, PositionSpecificity::TooDeep) }
        }
        if let Some(LayerContent { expanded, .. }) = layer_curr.content  && ((!require_visible) || expanded) { (layer_curr, PositionSpecificity::TooShallow) }
        else { (layer_curr, PositionSpecificity::JustRight) }
    }

    fn get_layer<'a>(&self, board:&'a LayerState, require_visible:bool) -> &'a LayerState {
        let (layer, specificity) = self.get_layer_checked(board, require_visible);
        if matches!(specificity, PositionSpecificity::TooDeep) { panic!() }
        layer
    }

    fn get_layer_mut_checked<'a>(&self, board:&'a mut LayerState, require_visible:bool) -> (&'a mut LayerState, PositionSpecificity) {
        let pos = self.as_ref();
        let mut layer_curr = board;
        for direction in pos.iter().copied() {
            if let Some(LayerContent { ref mut further, .. }) = layer_curr.content {
                layer_curr = &mut further[direction];
            } else { return (layer_curr, PositionSpecificity::TooDeep) }
        }
        if let Some(LayerContent { expanded, .. }) = layer_curr.content && ((!require_visible) || expanded) { (layer_curr, PositionSpecificity::TooShallow) }
        else { (layer_curr, PositionSpecificity::JustRight) }
    }

    fn get_layer_mut<'a>(&self, board:&'a mut LayerState, require_visible:bool) -> &'a mut LayerState {
        let (layer, specificity) = self.get_layer_mut_checked(board, require_visible);
        if matches!(specificity, PositionSpecificity::TooDeep) { panic!() }
        layer
    }

    fn from_vec2_visible(mut vec2: World<Vec2>, board:&LayerState) -> Option<Position> {
        if vec2.as_ref().x < 0. || vec2.as_ref().x >= 1. || vec2.as_ref().y < 0. || vec2.as_ref().y >= 1. {
            return None;
        }

        const F13:f64 = 1./3.;
        const F23:f64 = 2./3.;

        let mut pos:Vec<Direction> = vec![];
        let mut layer = board;
        loop {
            let Some(LayerContent { expanded: true, further }) = &layer.content else { break };
            let dir = match (vec2.as_ref().x, vec2.as_ref().y) {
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
            vec2 -= (dir * 1. + Vec2::new(1., 1.)).wrapped();
            layer = &further[dir];
        }
        Some(pos.into())
    }
}
