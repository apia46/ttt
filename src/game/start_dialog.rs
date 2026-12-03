use educe::Educe;
use vello::kurbo::{Line, Point, Size};

use crate::{game::STYLE, input::{InputState, MouseInput}, render::Renderer, space::{Context, Contexted, Space}, ui::{button::simple::{NewSimpleButtonArgs, SimpleButton}, label::{Label, NewLabelArgs}, slider::simple::{NewSimpleSliderArgs, SimpleSlider}, switch::labelled::{LabelledSwitch, NewLabelledSwitchArgs}}};

#[derive(Educe)]
#[educe(Default)]
pub struct StartDialog<T:Context> {
    #[educe(Default=board_size_label())]
    board_size_label:Label<T>,
    #[educe(Default=board_size_switch())]
    board_size_switch:LabelledSwitch<T>,
    board_size:BoardSize<T>,
    #[educe(Default=start_button())]
    start_button:SimpleButton<'static, T>,
}

#[derive(Educe)]
#[educe(Default)]
enum BoardSize<T:Context> {
    Dynamic,
    #[educe(Default)]
    Fixed(#[educe(Default=fixed_board_size_slider())] SimpleSlider<T>),
}

fn board_size_label<T:Context>() -> Label<T> {
    Label::new(NewLabelArgs {
        text: "Board size:".into(), position: Point::new(-200., -200.).wrapped(),
        style: STYLE.into(), center: (false, true),
    })
}

fn board_size_switch<T:Context>() -> LabelledSwitch<T> {
    LabelledSwitch::new(NewLabelledSwitchArgs {
        position: Point::new(-190., -170.).wrapped(), value: false, style: STYLE.into(),
        disabled: false, text_off: "Fixed", text_on: "Dynamic",
    })
}

fn fixed_board_size_slider<T:Context>() -> SimpleSlider<T> {
    SimpleSlider::new(NewSimpleSliderArgs {
        line: Line::new(Point::new(-190., -130.), Point::new(50., -130.)).wrapped(),
        range: (1..=16).into(), value: 2, disabled: false, style: STYLE.into()
    })
}

fn start_button<T:Context>() -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Contexted::from_center_size(Point::new(0., 200.).wrapped(), Size::new(100., 50.).wrapped()),
        text: "Start", style: STYLE.into(), disabled: false
    })
}

impl<T:Context> StartDialog<T> {
    pub fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        self.board_size_label.draw(renderer, state);
        self.board_size_switch.draw(renderer, state);
        match self.board_size {
            BoardSize::Dynamic => {},
            BoardSize::Fixed(ref mut slider) => {
                slider.draw(renderer, state);
            }
        }
        self.start_button.draw(renderer, state);
    }

    pub fn mouse_moved(&mut self, input_state:&InputState, state:T::State<'_>) -> bool {
        self.board_size_switch.mouse_moved(input_state, state);
        match self.board_size {
            BoardSize::Dynamic => {},
            BoardSize::Fixed(ref mut slider) => {
                slider.mouse_moved(input_state, state);
            }
        }
        self.start_button.mouse_moved(input_state, state);
        true
    }

    /// returns whether or not the game is started
    pub fn mouse_input(&mut self, input:&mut MouseInput) -> bool {
        if let Some(result) = self.board_size_switch.mouse_input(input) {
            self.board_size = if !result { BoardSize::Fixed(fixed_board_size_slider()) }
            else { BoardSize::Dynamic };
        }
        match self.board_size {
            BoardSize::Dynamic => {},
            BoardSize::Fixed(ref mut slider) => {
                slider.mouse_input(input);
            }
        }
        self.start_button.mouse_input(input)
    }

    pub fn fixed_size(&self) -> Option<usize> {
        if let BoardSize::Fixed(slider) = &self.board_size { Some(slider.value()) } else { None }
    }
}

