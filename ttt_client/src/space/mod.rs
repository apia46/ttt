use std::marker::PhantomData;

use vello::kurbo::Affine;

mod camera;
mod impls;

pub mod anchor;
pub mod offset;


#[allow(unused)]
pub use camera::{Camera, World, WorldContext};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Contexted<T:Space, U:Context> {
    inner: T,
    _context: PhantomData<U>,
}

/// something within 2d space
#[allow(unused)]
pub trait Space : Copy + PartialEq {
    fn apply(self, transform:Affine) -> Self;

    fn to_screen(self) -> Screen<Self> {
        Screen::wrap(self)
    }

    fn to_context<'a, T:Context>(self, state:T::State<'a>) -> Contexted<Self, T> {
        Contexted::from_screen(self.to_screen(), state)
    }

    /// escape hatch; be careful
    fn wrapped<T:Context>(self) -> Contexted<Self, T> {
        Contexted::wrap(self)
    }
}

pub trait Context : Copy + PartialEq + std::fmt::Debug + Default + 'static {
    type State<'a> : Copy;
    fn transform_from<'a>(state:Self::State<'a>) -> Affine;
    fn transform_to<'a>(state:Self::State<'a>) -> Affine {
        Self::transform_from(state).inverse()
    }
}

impl<T:Space, U:Context> Contexted<T, U> {
    /// escape hatch; be careful
    pub fn cast<V:Context>(self) -> Contexted<T, V> {
        Contexted::wrap(self.inner)
    }

    /// escape hatch; be careful
    pub fn to_inner(self) -> T {
        self.inner
    }

    /// escape hatch; be careful
    pub fn as_mut(&mut self) -> &mut T {
        &mut self.inner
    }

    /// escape hatch; be careful
    pub fn as_ref(&self) -> &T {
        &self.inner
    }

    pub fn map<V:Space>(self, f:impl Fn(T)->V) -> Contexted<V, U> {
        (f)(self.inner).wrapped()
    }

    pub const fn wrap(inner:T) -> Self {
        Self { inner, _context: PhantomData }
    }

    pub fn to_screen<'a>(self, state:U::State<'a>) -> Screen<T> {
        self.inner.apply(U::transform_to(state).inverse()).wrapped()
    }

    pub fn from_screen<'a>(value:Screen<T>, state:U::State<'a>) -> Self {
        value.inner.apply(U::transform_to(state)).wrapped()
    }
}

impl<T:Space> Contexted<T, ScreenContext> {
    pub fn convert<'a, U:Context>(self, state:U::State<'a>) -> Contexted<T, U> {
        Contexted::from_screen(self, state)
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct ScreenContext;

pub type Screen<T> = Contexted<T, ScreenContext>;

impl Context for ScreenContext {
    type State<'a> = ();
    fn transform_from<'a>(_state:Self::State<'a>) -> Affine { Affine::IDENTITY }
}

impl<T:Context, U:Context> Context for (T, U) {
    type State<'a> = (T::State<'a>, U::State<'a>);
    fn transform_from<'a>(state:Self::State<'a>) -> Affine {
        T::transform_from(state.0) * U::transform_from(state.1)
    }
}

impl<T:Space, U:Context, V:Context> Contexted<T, (U, V)> {
    pub fn out(self, state:V::State<'_>) -> Contexted<T, U> {
        Contexted::<T,V>::wrap(self.inner).to_screen(state).cast()
    }
}

