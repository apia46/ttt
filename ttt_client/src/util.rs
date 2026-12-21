use std::{ops::{Add, Div, Mul, Sub}, range::RangeInclusive, time::Duration};

use jiff::{Timestamp, fmt::strtime, tz::TimeZone};
use vello::{kurbo::{Point, Vec2}, peniko::Color};

use crate::space::{Context, Contexted, Space};

pub trait Lerp<T> {
    #[must_use]
    fn lerp(self, from:T, to:T) -> T;
}

pub trait Lerpable: Sized + Mul<f64, Output=Self> + Add<Output=Self> + Sub<Output=Self> {}

impl<T> Lerp<T> for f64 where T: Lerpable {
    fn lerp(mut self, from:T, to:T) -> T {
        self = self.clamp(0., 1.);
        from * (1. - self) + to * self
    }
}

impl Lerpable for f64 {}
impl Lerpable for Vec2 {}
impl<T:Context> Lerpable for Contexted<Vec2,T> {}

impl Lerp<Point> for f64 {
    fn lerp(self, from:Point, to:Point) -> Point {
        self.lerp(from.to_vec2(), to.to_vec2()).to_point()
    }
}
impl<T:Context> Lerp<Contexted<Point,T>> for f64 {
    fn lerp(self, from:Contexted<Point,T>, to:Contexted<Point,T>) -> Contexted<Point,T> {
        self.lerp(from.to_vec2(), to.to_vec2()).to_point()
    }
}
impl Lerp<Color> for f64 {
    fn lerp(self, from:Color, to:Color) -> Color {
        let value = self.clamp(0., 1.) as f32;
        from * (1. - value) + to * value
    }
}

#[allow(unused)]
pub trait Remap: Sized {
    #[must_use]
    fn remap(self, from: (Self, Self), to: (Self, Self)) -> Self;
}

#[allow(unused)]
pub trait Remapable: Lerp<Self> + Sub<Output=Self> + Copy + Div<Output=Self> + num_traits::float::Float {}

impl<T> Remap for T where T: Remapable {
    fn remap(mut self, (from_low, from_high): (Self, Self), (to_low, to_high): (Self, Self)) -> Self {
        self = self.clamp(from_low, from_high);
        ((self - from_low) / (from_high - from_low)).lerp(to_low, to_high)
    }
}

impl Remapable for f64 {}

pub trait ComponentWise {
    #[allow(unused)]
    #[must_use]
    fn mul(self, value:Self) -> Self;
    #[allow(unused)]
    #[must_use]
    fn div(self, value:Self) -> Self;
}

impl ComponentWise for Vec2 {
    fn mul(self, value:Self) -> Self {
        Vec2::new(self.x * value.x, self.y * value.y)
    }

    fn div(self, value:Self) -> Self {
        Vec2::new(self.x / value.x, self.y / value.y)
    }
}

impl<T:Context> ComponentWise for Contexted<Vec2, T> {
    fn mul(self, value:Self) -> Self {
        ComponentWise::mul(self.to_inner(), value.to_inner()).wrapped()
    }

    fn div(self, value:Self) -> Self {
        ComponentWise::div(self.to_inner(), value.to_inner()).wrapped()
    }
}

/// multiplicative lerp
#[allow(unused)]
pub trait Merp<T> {
    #[must_use]
    fn merp(self, from:T, to:T) -> T;
}

pub trait RangeLerp<T> {
    fn lerp(self, t:f64) -> T;
    fn unlerp(self, v:T) -> f64;
}

impl RangeLerp<usize> for RangeInclusive<usize> {
    fn lerp(self, t:f64) -> usize {
        self.start + (t.clamp(0., 1.) * (self.last - self.start) as f64).round() as usize
    }

    fn unlerp(self, v:usize) -> f64 {
        (v - self.start) as f64 / (self.last - self.start) as f64
    }
}

pub fn format_timestamp(timestamp:Timestamp, f:&str) -> strtime::Display<'_> {
    timestamp.to_zoned_datetime(TimeZone::system()).strftime(f)
}

pub fn format_mins_secs(duration:Duration) -> String {
    let mins = duration.as_secs() / 60;
    let secs = duration.as_secs() % 60;
    format!("{mins}:{secs:02}")
}

pub fn format_secs_millis(duration:Duration) -> String {
    let secs = duration.as_secs_f64();
    format!("{secs:.2}")
}

