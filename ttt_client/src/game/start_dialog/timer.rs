use std::time::Duration;

use educe::Educe;
use macros::make_layout;
use vello::kurbo::{Line, Point};

use crate::{game::STYLE, input::MouseInput, space::{Context, Space}, ui::{HasContext, layout::{Layout, item}, slider::simple::{NewSimpleSliderArgs, SimpleSlider}}, util};

#[derive(Educe)]
#[educe(Default)]
pub struct TimerSettings<T:Context> {
    #[educe(Default=time_slider().into())]
    time_slider: item!(SimpleSlider<T>),
}

const TICKS:usize = 18;

const TIMER_VALUES:[Duration; TICKS] = [
    Duration::from_secs(30),
    Duration::from_secs(60),
    Duration::from_secs(90),
    Duration::from_secs(120),
    Duration::from_secs(180),
    Duration::from_secs(240),
    Duration::from_secs(300),
    Duration::from_secs(480),
    Duration::from_secs(600),
    Duration::from_secs(900),
    Duration::from_secs(1200),
    Duration::from_secs(1800),
    Duration::from_secs(2700),
    Duration::from_secs(3600),
    Duration::from_secs(4500),
    Duration::from_secs(5400),
    Duration::from_secs(6300),
    Duration::from_secs(7200),
];

fn time_slider<T:Context>() -> SimpleSlider<T> {
    SimpleSlider::new(NewSimpleSliderArgs {
        line: Line::new(Point::ZERO, Point::new(220., 0.)).wrapped(),
        range: (0..=(TICKS-1)).into(), value: 10, disabled: false, style: STYLE.into(),
        to_string: |v| util::format_mins_secs(TIMER_VALUES[v])
    })
}

impl<T:Context> HasContext for TimerSettings<T> {
    type Ctx = T;
}

pub fn timer_settings<T:Context>() -> Layout<TimerSettings<T>> {
    make_layout!(_:TimerSettings<T>, Point::ZERO.wrapped(), vert(5.) {
        time_slider+i
    })
}

impl<T:Context> TimerSettings<T> {
    pub fn mouse_input(&mut self, input:&mut MouseInput) {
        self.time_slider.mouse_input(input);
    }

    pub fn timer(&self) -> Duration {
        TIMER_VALUES[self.time_slider.value()]
    }
}

