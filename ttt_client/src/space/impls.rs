use std::ops::{Add, Sub, Mul, Div, AddAssign, SubAssign, MulAssign, DivAssign};

use vello::kurbo::{Affine, Circle, Line, Point, Rect, Size, Vec2};

use crate::space::{Context, Contexted, Space};

impl Space for Point { fn apply(self, transform:Affine) -> Self { transform * self } }

impl Space for Vec2 {
    fn apply(self, transform:Affine) -> Self {
        (transform.with_translation(Vec2::ZERO) * self.to_point()).to_vec2()
    }
}

impl Space for vello::kurbo::Size {
    fn apply(self, transform:Affine) -> Self {
        self.to_vec2().apply(transform).to_size()
    }
}

// skewing is lossy
impl Space for Rect {
    fn apply(self, transform:Affine) -> Self {
        Rect::from_center_size(self.center().apply(transform), self.size().apply(transform))
    }
}

impl Space for Line {
    fn apply(self, transform:Affine) -> Self {
        Line::new(self.p0.apply(transform), self.p1.apply(transform))
    }
}

// skewing is lossy
impl Space for Circle {
    fn apply(self, transform:Affine) -> Self {
        Circle::new(self.center.apply(transform), self.radius * transform.spectral_norm())
    }
}

impl<T:Space+Default, U:Context> Default for Contexted<T, U> {
    fn default() -> Self {
        T::default().wrapped()
    }
}

macro_rules! operation {
    ($name:ident, $name_assign:ident, $fn:ident, $fn_assign:ident) => {
        impl<T:Space+$name<V>, U:Context, V:Space> $name<Contexted<V, U>> for Contexted<T, U> where <T as $name<V>>::Output : Space {
            type Output = Contexted<T::Output, U>;
            fn $fn(self, rhs: Contexted<V, U>) -> Self::Output {
                self.inner.$fn(rhs.inner).wrapped()
            }
        }

        impl<T:Space+$name_assign<V>, U:Context, V:Space> $name_assign<Contexted<V, U>> for Contexted<T, U> {
            fn $fn_assign(&mut self, rhs: Contexted<V, U>) {
                self.inner.$fn_assign(rhs.inner);
            }
        }
    };
}
operation!(Add, AddAssign, add, add_assign);
operation!(Sub, SubAssign, sub, sub_assign);
operation!(Mul, MulAssign, mul, mul_assign);

trait Scalar {}
impl Scalar for f64 {}

impl<T:Space+Mul<V>, U:Context, V:Scalar> Mul<V> for Contexted<T, U> where <T as Mul<V>>::Output : Space {
    type Output = Contexted<T::Output, U>;
    fn mul(self, rhs:V) -> Self::Output {
        self.inner.mul(rhs).wrapped()
    }
}

impl<T:Space+MulAssign<V>, U:Context, V:Scalar> MulAssign<V> for Contexted<T, U> {
    fn mul_assign(&mut self, rhs:V) {
        self.inner.mul_assign(rhs);
    }
}

impl<T:Space+Div<V>, U:Context, V:Scalar> Div<V> for Contexted<T, U> where <T as Div<V>>::Output : Space {
    type Output = Contexted<T::Output, U>;
    fn div(self, rhs:V) -> Self::Output {
        self.inner.div(rhs).wrapped()
    }
}

impl<T:Space+DivAssign<V>, U:Context, V:Scalar> DivAssign<V> for Contexted<T, U> {
    fn div_assign(&mut self, rhs:V) {
        self.inner.div_assign(rhs);
    }
}

#[allow(unused)]
impl<T:Context> Contexted<Vec2, T> {
    pub fn new(x:f64, y:f64) -> Self {
        Vec2::new(x, y).wrapped()
    }

    pub fn to_point(self) -> Contexted<Point, T> {
        self.inner.to_point().wrapped()
    }
}

impl<T:Context> Contexted<Point, T> {
    pub fn new(x:f64, y:f64) -> Self {
        Point::new(x, y).wrapped()
    }

    pub fn to_vec2(self) -> Contexted<Vec2, T> {
        self.inner.to_vec2().wrapped()
    }

    pub fn distance_squared(self, other:Self) -> f64 {
        self.inner.distance_squared(other.inner)
    }
}

#[allow(unused)]
impl<T:Context> Contexted<Size, T> {
    pub fn new(x:f64, y:f64) -> Self {
        Size::new(x, y).wrapped()
    }

    pub fn to_vec2(self) -> Contexted<Vec2, T> {
        self.inner.to_vec2().wrapped()
    }
}

#[allow(unused)]
impl<T:Context> Contexted<Rect, T> {
    pub fn from_points(p0:Contexted<impl Space+Into<Point>, T>, p1:Contexted<impl Space+Into<Point>, T>) -> Self {
        Rect::from_points(p0.inner, p1.inner).wrapped()
    }

    pub fn from_center_size(center:Contexted<impl Space+Into<Point>, T>, size: Contexted<impl Space+Into<Size>, T>) -> Self {
        Rect::from_center_size(center.inner, size.inner).wrapped()
    }

    pub fn from_origin_size(origin:Contexted<impl Space+Into<Point>, T>, size: Contexted<impl Space+Into<Size>, T>) -> Self {
        Rect::from_origin_size(origin.inner, size.inner).wrapped()
    }
    
    pub fn union(&self, other: Self) -> Self {
        self.inner.union(other.inner).wrapped()
    }

    pub fn center(&self) -> Contexted<Point, T> {
        self.inner.center().wrapped()
    }

    pub fn origin(&self) -> Contexted<Point, T> {
        self.inner.origin().wrapped()
    }

    pub fn size(&self) -> Contexted<Size, T> {
        self.inner.size().wrapped()
    }

    pub fn contains(&self, point:Contexted<impl Space+Into<Point>, T>) -> bool {
        self.inner.contains(point.inner)
    }
}

// https://stackoverflow.com/questions/849211/shortest-distance-between-a-point-and-a-line-segment
impl<T:Context> Contexted<Line, T> {
    pub fn new(p0:Contexted<impl Space+Into<Point>, T>, p1:Contexted<impl Space+Into<Point>, T>) -> Self {
        Line::new(p0.to_inner(), p1.to_inner()).wrapped()
    }

    pub fn start(&self) -> Contexted<Point, T> {
        self.inner.p0.wrapped()
    }

    pub fn end(&self) -> Contexted<Point, T> {
        self.inner.p1.wrapped()
    }

    /// how far along the line the point is
    /// if the line has 0 length then this returns 0
    pub fn project(&self, point:Contexted<Point, T>) -> f64 {
        let Line { p0: v, p1: w } = self.inner;
        let p = point.inner;
        let l2 = v.distance_squared(w);
        if l2 == 0.0 { return 0.0 }
        (p-v).dot(w-v) / l2
    }

    pub fn project_clamped(&self, point:Contexted<Point,T>) -> f64 {
        self.project(point).clamp(0., 1.)
    }

    pub fn distance_squared(&self, point:Contexted<Point, T>) -> f64 {
        point.distance_squared(self.along(self.project_clamped(point)))
    }

    pub fn along(&self, distance:f64) -> Contexted<Point, T> {
        let Line { p0: v, p1: w } = self.inner;
        (v + distance * (w-v)).wrapped()
    }
}

impl<T:Context> Contexted<Circle, T> {
    pub fn new(center:Contexted<impl Space+Into<Point>, T>, radius:f64) -> Self {
        Circle::new(center.to_inner(), radius).wrapped()
    }
}

