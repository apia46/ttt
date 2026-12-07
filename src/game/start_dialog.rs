use std::ops::{Deref, DerefMut};

use educe::Educe;
use vello::kurbo::{Line, Point, Size};

use crate::{game::STYLE, input::{InputState, MouseInput}, render::Renderer, space::{Context, Contexted, Space}, ui::{Draw, Interact, button::simple::{NewSimpleButtonArgs, SimpleButton}, layout::{ItemsHolder, Layout, interact, item, make_layout}, slider::simple::{NewSimpleSliderArgs, SimpleSlider}, switch::labelled::{LabelledSwitch, NewLabelledSwitchArgs}}};

#[derive(Educe)]
#[educe(Default)]
pub struct StartDialog<T:Context> {
    #[educe(Default=layout())]
    layout: Layout<Items<T>, T>,
}

#[derive(Educe)]
#[educe(Default)]
struct Items<T:Context> {
    #[educe(Default=domain_switch().into())]
    domain_switch: item!(LabelledSwitch<T>),
    #[educe(Default=board_size_switch().into())]
    board_size_switch: item!(LabelledSwitch<T>),
    board_size: item!(BoardSize<T>),
    #[educe(Default=start_button().into())]
    start_button: item!(SimpleButton<'static, T>),
    #[educe(Default=load_button().into())]
    load_button: item!(SimpleButton<'static, T>),
}

impl<T:Context> ItemsHolder<T> for Items<T> {
    fn interacts(&mut self) -> impl IntoIterator<Item=&mut dyn Interact<T>> {
        [interact!(&mut self.domain_switch), interact!(&mut self.board_size_switch), interact!(&mut self.start_button), interact!(&mut self.load_button), interact!(&mut self.board_size)]
    }
}

#[derive(Educe)]
#[educe(Default)]
enum BoardSize<T:Context> {
    Dynamic,
    #[educe(Default)]
    Fixed(#[educe(Default=fixed_board_size_slider())] SimpleSlider<T>),
}

impl<T:Context> Draw<T> for BoardSize<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        match self {
            BoardSize::Dynamic => {},
            BoardSize::Fixed(slider) => {
                slider.draw(renderer, state);
            }
        }
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<vello::kurbo::Rect, T>> {
        match self {
            BoardSize::Dynamic => None,
            BoardSize::Fixed(slider) => slider.get_rect(renderer)
        }
    }
}

impl<T:Context> Interact<T> for BoardSize<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:T::State<'_>) {
        match self {
            BoardSize::Dynamic => {},
            BoardSize::Fixed(slider) => {
                slider.mouse_moved(input_state, state);
            }
        }
    }
}


fn layout<T:Context>() -> Layout<Items<T>, T> {
    let items = Items::default();
    make_layout!(items:Items<T>, #vert(4.) {
        domain_switch,
        board_size_switch,
        board_size,
        #space(16.),
        #horiz(16.) {
            start_button, load_button,
        },
    })
}

fn domain_switch<T:Context>() -> LabelledSwitch<T> {
    LabelledSwitch::new(NewLabelledSwitchArgs {
        position: Point::new(-190., -100.).wrapped(), value: false, style: STYLE.into(),
        disabled: false, text_desc: "Domain:", text_off: "Shared", text_on: "Seperate",
    })
}

fn board_size_switch<T:Context>() -> LabelledSwitch<T> {
    LabelledSwitch::new(NewLabelledSwitchArgs {
        position: Point::new(-190., -170.).wrapped(), value: false, style: STYLE.into(),
        disabled: false, text_desc: "Board size:", text_off: "Fixed", text_on: "Dynamic",
    })
}

fn fixed_board_size_slider<T:Context>() -> SimpleSlider<T> {
    SimpleSlider::new(NewSimpleSliderArgs {
        line: Line::new(Point::new(-170., -130.), Point::new(50., -130.)).wrapped(),
        range: (1..=16).into(), value: 2, disabled: false, style: STYLE.into()
    })
}

fn start_button<T:Context>() -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Contexted::from_center_size(Point::ZERO.wrapped(), Size::new(100., 50.).wrapped()),
        text: "Start", style: STYLE.into(), disabled: false
    })
}

#[must_use]
fn load_button<T:Context>() -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Contexted::from_center_size(Point::ZERO.wrapped(), Size::new(150., 50.).wrapped()),
        text: "Load from file", style: STYLE.into(), disabled: false,
    })
}

pub enum Outcome {
    New, LoadFromFile
}

impl<T:Context> Draw<T> for StartDialog<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        self.layout.draw(renderer, state);
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<vello::kurbo::Rect, T>> {
        self.layout.get_rect(renderer)
    }
}

impl<T:Context> Interact<T> for StartDialog<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:<T as Context>::State<'_>) {
        self.layout.mouse_moved(input_state, state);
    }
}

impl<T:Context> StartDialog<T> {
    pub fn mouse_input(&mut self, input:&mut MouseInput) -> Option<Outcome> {
        if let Some(result) = self.layout.board_size_switch.mouse_input(input) {
            *self.layout.board_size.deref_mut() = if !result { BoardSize::Fixed(fixed_board_size_slider()) }
            else { BoardSize::Dynamic };
        }
        self.layout.domain_switch.mouse_input(input);
        match self.layout.board_size.deref_mut() {
            BoardSize::Dynamic => {},
            BoardSize::Fixed(slider) => {
                slider.mouse_input(input);
            }
        }
        if self.layout.start_button.mouse_input(input) { Some(Outcome::New) }
        else if self.layout.load_button.mouse_input(input) { Some(Outcome::LoadFromFile) }
        else { None }
    }

    pub fn fixed_size(&self) -> Option<usize> {
        if let BoardSize::Fixed(slider) = self.layout.board_size.deref() { Some(slider.value()) } else { None }
    }

    pub fn seperate_domains(&self) -> bool {
        self.layout.domain_switch.value()
    }
}

