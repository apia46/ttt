use vello::{kurbo::{Point, Rect, Size}, peniko::Color};

use crate::{input::{InputState, MouseInput}, render::{Renderer, draw}, space::{Context, Contexted, Space, offset::OffsetContext}, ui::{self, Draw, HasContext, Interact, Populate, button::{self, simple::{NewSimpleButtonArgs, SimpleButton}}, popup::{NewPopupArgs, Popup}}};

pub struct ChoicePopup<'a, T:Context> {
    inner: Popup<T>,
    text: &'a str,
    style: Style,
    yes_button: SimpleButton<'static, (T, OffsetContext)>,
    no_button: SimpleButton<'static, (T, OffsetContext)>,
}

pub struct NewChoicePopupArgs<'a, T:Context> {
    pub rect: Contexted<vello::kurbo::Rect, T>,
    pub text: &'a str,
    pub style: Style,
}

#[derive(Clone, Copy)]
pub struct Style {
    pub fill_color: Color,
    pub hover_fill_color: Color,
    pub border_color: Color,
    pub text_color: Color,
    pub accent_confirm_color: Color,
    pub accent_decline_color: Color,
    pub font_size: f32,
    pub button_font_size: f32,
}

impl From<ui::Style> for Style {
    fn from(value: ui::Style) -> Self {
        let ui::Style {
            fill_color, hover_fill_color, border_color,
            text_color, accent_confirm_color, accent_decline_color,
            font_size, button_font_size, ..
        } = value;
        Style { fill_color, hover_fill_color, border_color, text_color, accent_confirm_color, accent_decline_color, font_size, button_font_size }
    }
}

fn yes_button<T:Context>(style:Style) -> SimpleButton<'static, T> {
    let Style {
        fill_color, hover_fill_color,
        text_color, accent_confirm_color, button_font_size, ..
    } = style;
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Contexted::from_center_size(Point::new(-50., 20.).wrapped(), Size::new(50., 20.).wrapped()),
        text: "Yes", style: button::simple::Style {
            fill_color, hover_fill_color, text_color, border_color:accent_confirm_color, font_size:button_font_size
        }, disabled: false,
    })
}

fn no_button<T:Context>(style:Style) -> SimpleButton<'static, T> {
    let Style {
        fill_color, hover_fill_color,
        text_color, accent_decline_color, button_font_size, ..
    } = style;
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Contexted::from_center_size(Point::new(50., 20.).wrapped(), Size::new(50., 20.).wrapped()),
        text: "No", style: button::simple::Style {
            fill_color, hover_fill_color, text_color, border_color:accent_decline_color, font_size:button_font_size
        }, disabled: false,
    })
}

macro_rules! state {
    ($self:expr, $state:expr) => {
        ($state, $self.inner.rect.center().to_vec2().to_inner())
    };
}

pub enum Outcome { Yes, No }

impl<'a, T:Context> ChoicePopup<'a, T> {
    pub fn new(args:NewChoicePopupArgs<'a, T>) -> Self {
        let NewChoicePopupArgs { rect, text, style } = args;
        ChoicePopup {
            inner: Popup::new(NewPopupArgs {
                rect, fill_color: style.fill_color, border_color: style.border_color, text: None
            }), text, style, yes_button: yes_button::<(T, OffsetContext)>(style), no_button: no_button::<(T, OffsetContext)>(style)
        }
    }

    pub fn mouse_input(&mut self, input:&mut MouseInput) -> Option<Outcome> {
        let yes = self.yes_button.mouse_input(input);
        let no = self.no_button.mouse_input(input);
        if yes { Some(Outcome::Yes) }
        else if no { Some(Outcome::No) }
        else { None }
    }
}

impl<T:Context> HasContext for ChoicePopup<'_, T> {
    type Ctx = T;
}

impl<T:Context> Draw for ChoicePopup<'_, T> {
    fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        self.inner.text.populate(renderer, draw::BuildTextArgs {
            text: self.text, font_size: self.style.font_size, color: self.style.text_color, center: (true, true)
        });
        self.inner.draw(renderer, state);
        let state = state!(self, state);
        self.yes_button.draw(renderer, state);
        self.no_button.draw(renderer, state);
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, T>> {
        self.inner.get_rect(renderer)
    }
}

impl<T:Context> Interact for ChoicePopup<'_, T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:T::State<'_>) {
        let state = state!(self, state);
        self.yes_button.mouse_moved(input_state, state);
        self.no_button.mouse_moved(input_state, state);
    }
}

