use macros::HasContext;
use vello::{kurbo::{Point, Rect, Vec2}, peniko::Color};

use crate::{input::{InputState, MouseInput}, render::Renderer, space::{Context, Contexted, Space, offset::OffsetContext}, ui::{self, Draw, Interact, Union, label::{self, Label, NewLabelArgs}, switch::{NewSwitchArgs, Switch}}};

#[derive(HasContext)]
pub struct LabelledSwitch<T:Context> {
    inner: Switch<(T, OffsetContext)>,
    text_off: &'static str,
    text_on: &'static str,
    label_pre: Label<T>,
    label_post: Label<(T, OffsetContext)>,
}

pub struct NewLabelledSwitchArgs<T:Context> {
    pub position: Contexted<Point, T>,
    pub value: bool,
    pub style: Style,
    pub disabled: bool,
    pub text_desc: &'static str,
    pub text_off: &'static str,
    pub text_on: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub back_color: Color,
    pub fill_color: Color,
    pub knob_color: Color,
    pub font_size: f32,
    pub text_color: Color,
}

impl From<ui::Style> for Style {
    fn from(value: ui::Style) -> Self {
        let ui::Style { slider_back_color, fill_color, font_size, text_color, .. } = value;
        Style { back_color:slider_back_color, fill_color, knob_color:text_color, font_size, text_color }
    }
}

macro_rules! state {
    ($self:expr, $state:expr) => {
        ($state, Vec2::new($self.label_pre.width() + 20., 0.))
    };
}

impl<T:Context> LabelledSwitch<T> {
    pub fn preset_off(text_desc:&'static str, text_off:&'static str, text_on:&'static str, style:ui::Style) -> Self {
        LabelledSwitch::new(NewLabelledSwitchArgs {
            position: Point::ZERO.wrapped(), value: false, style: style.into(),
            disabled: false, text_desc, text_off, text_on,
        })
    }

    #[expect(unused)]
    pub fn preset_on(text_desc:&'static str, text_off:&'static str, text_on:&'static str, style:ui::Style) -> Self {
        LabelledSwitch::new(NewLabelledSwitchArgs {
            position: Point::ZERO.wrapped(), value: true, style: style.into(),
            disabled: false, text_desc, text_off, text_on,
        })
    }

    pub fn new(args:NewLabelledSwitchArgs<T>) -> Self {
        let NewLabelledSwitchArgs { position, value, style, disabled, text_desc, text_off, text_on } = args;
        let Style { back_color, fill_color, knob_color, font_size, text_color } = style;
        let position_c = position.cast();
        LabelledSwitch {
            inner: Switch::new(NewSwitchArgs { position: position_c, value, back_color, fill_color, knob_color, disabled }),
            text_off, text_on,
            label_pre: Label::new(NewLabelArgs {
                text: text_desc.into(), position, style: label::Style { font_size, text_color }, center: (false, true)
            }),
            label_post: Label::new(NewLabelArgs {
                text: if value { text_on } else { text_off }.into(), position: position_c+Vec2::new(40., 0.).wrapped(),
                style: label::Style { font_size, text_color }, center: (false, true)
            })
        }
    }

    pub fn mouse_input(&mut self, input:&mut MouseInput) -> Option<bool> {
        let result = self.inner.mouse_input(input);
        if let Some(value) = result {
            self.label_post.text = if value { self.text_on } else { self.text_off }.into()
        }
        result
    }

    pub fn value(&self) -> bool {
        self.inner.value
    }
}

impl<T:Context> Draw for LabelledSwitch<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        self.label_pre.draw(renderer, state);
        self.inner.draw(renderer, state!(self, state));
        self.label_post.draw(renderer, state!(self, state));
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, T>> {
        let a = self.label_pre.get_rect(renderer);
        let b = self.inner.get_rect(renderer).map(|r| r.out( Vec2::new(self.label_pre.width() + 20., 0.)));
        let c = self.label_post.get_rect(renderer).map(|r| r.out(Vec2::new(self.label_pre.width() + 20., 0.)));
        a.union(b).union(c)
    }
}

impl<T:Context> Interact for LabelledSwitch<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:T::State<'_>) {
        self.inner.mouse_moved(input_state, state!(self, state));
    }
}

