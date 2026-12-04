use educe::Educe;
use vello::kurbo::{Line, Point, Size};

use crate::{game::STYLE, input::{InputState, MouseInput}, render::Renderer, space::{Context, Contexted, Space}, ui::{button::simple::{NewSimpleButtonArgs, SimpleButton}, slider::simple::{NewSimpleSliderArgs, SimpleSlider}, switch::labelled::{LabelledSwitch, NewLabelledSwitchArgs}}};

#[derive(Educe)]
#[educe(Default)]
pub struct StartDialog<T:Context> {
    #[educe(Default=domain_switch())]
    domain_switch:LabelledSwitch<T>,
    #[educe(Default=board_size_switch())]
    board_size_switch:LabelledSwitch<T>,
    board_size:BoardSize<T>,
    #[educe(Default=start_button())]
    start_button:SimpleButton<'static, T>,
    #[educe(Default=load_button())]
    pub load_button:SimpleButton<'static, T>,
}

#[derive(Educe)]
#[educe(Default)]
enum BoardSize<T:Context> {
    Dynamic,
    #[educe(Default)]
    Fixed(#[educe(Default=fixed_board_size_slider())] SimpleSlider<T>),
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
        rect: Contexted::from_center_size(Point::new(0., 200.).wrapped(), Size::new(100., 50.).wrapped()),
        text: "Start", style: STYLE.into(), disabled: false
    })
}

#[must_use]
fn load_button<T:Context>() -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Contexted::from_center_size(Point::new(150., 200.).wrapped(), Size::new(150., 50.).wrapped()),
        text: "Load from file", style: STYLE.into(), disabled: false,
    })
}

pub enum Outcome {
    New, LoadFromFile
}

impl<T:Context> StartDialog<T> {
    pub fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        self.board_size_switch.draw(renderer, state);
        self.domain_switch.draw(renderer, state);
        match self.board_size {
            BoardSize::Dynamic => {},
            BoardSize::Fixed(ref mut slider) => {
                slider.draw(renderer, state);
            }
        }
        self.start_button.draw(renderer, state);
        self.load_button.draw(renderer, state);
    }

    pub fn mouse_moved(&mut self, input_state:&InputState, state:T::State<'_>) -> bool {
        self.board_size_switch.mouse_moved(input_state, state);
        self.domain_switch.mouse_moved(input_state, state);
        match self.board_size {
            BoardSize::Dynamic => {},
            BoardSize::Fixed(ref mut slider) => {
                slider.mouse_moved(input_state, state);
            }
        }
        self.start_button.mouse_moved(input_state, state);
        self.load_button.mouse_moved(input_state, state);
        true
    }

    pub fn mouse_input(&mut self, input:&mut MouseInput) -> Option<Outcome> {
        if let Some(result) = self.board_size_switch.mouse_input(input) {
            self.board_size = if !result { BoardSize::Fixed(fixed_board_size_slider()) }
            else { BoardSize::Dynamic };
        }
        self.domain_switch.mouse_input(input);
        match self.board_size {
            BoardSize::Dynamic => {},
            BoardSize::Fixed(ref mut slider) => {
                slider.mouse_input(input);
            }
        }
        if self.start_button.mouse_input(input) { Some(Outcome::New) }
        else if self.load_button.mouse_input(input) { Some(Outcome::LoadFromFile) }
        else { None }
    }

    pub fn fixed_size(&self) -> Option<usize> {
        if let BoardSize::Fixed(slider) = &self.board_size { Some(slider.value()) } else { None }
    }

    pub fn seperate_domains(&self) -> bool {
        self.domain_switch.value()
    }
}

