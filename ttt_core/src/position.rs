use std::ops::{Add, AddAssign, Index, IndexMut};

use serde::{Deserialize, Serialize};

use crate::{Direction};

// from big layers down to small layers
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Position(Box<[Direction]>);

#[derive(Clone, Copy, Debug)]
pub enum PositionSpecificity { TooShallow, JustRight, TooDeep }

impl Position {
    #[must_use]
    pub fn matches_at(&self, check:Direction, index:usize) -> bool {
        self.0.get(index).is_some_and(|d| *d == check)
    }

    #[must_use]
    pub fn depth(&self) -> usize {
        self.0.len()
    }

    #[must_use]
    pub fn out_one(&self) -> Option<Position> {
        if self.0.len() == 0 { return None }
        Some(Position(self.0[..self.0.len() - 1].iter().copied().collect()))
    }

    pub fn prepend(&self, direction:Direction) -> Position {
        Position([direction].iter().chain(&self.0).copied().collect())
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

    #[must_use]
    pub fn as_ref(&self) -> &[Direction] {
        &self.0
    }
}

impl From<Vec<Direction>> for Position {
    fn from(value: Vec<Direction>) -> Self {
        Position(value.into())
    }
}

impl Add<Direction> for Position {
    type Output = Position;
    fn add(self, rhs: Direction) -> Self::Output {
        Position(self.0.iter().copied().chain([rhs]).collect())
    }
}

impl AddAssign<Direction> for Position {
    fn add_assign(&mut self, rhs: Direction) {
        *self = self.clone() + rhs
    }
}

impl<T> Index<Direction> for [T; 9] {
    type Output = T;
    fn index(&self, index:Direction) -> &Self::Output {
        &self[index as usize]
    }
}

impl<T> IndexMut<Direction> for [T; 9] {
    fn index_mut(&mut self, index:Direction) -> &mut Self::Output {
        &mut self[index as usize]
    }
}

cfg_select! {
    feature = "client" => {
        use kurbo::Vec2;
        use std::ops::Mul;
        impl Mul<f64> for Direction {
            type Output = Vec2;
            fn mul(self, rhs: f64) -> Self::Output {
                match self {
                    Direction::TL => Vec2::new(-rhs, -rhs),
                    Direction::TM => Vec2::new(0., -rhs),
                    Direction::TR => Vec2::new(rhs, -rhs),
                    Direction::ML => Vec2::new(-rhs, 0.),
                    Direction::MM => Vec2::new(0., 0.),
                    Direction::MR => Vec2::new(rhs, 0.),
                    Direction::BL => Vec2::new(-rhs, rhs),
                    Direction::BM => Vec2::new(0., rhs),
                    Direction::BR => Vec2::new(rhs,rhs),
                }
            }
        }
    },
    _ => {}
}
