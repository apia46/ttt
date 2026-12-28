use std::{ops::DerefMut, path::Path, time::Duration};

use educe::Educe;
use macros::{HasContext, make_layout};
use vello::kurbo::{Line, Point, Size};

use crate::{app::OtherEvent, game::{STYLE, start_dialog::{load_button::LoadButton, online::OnlineSettings, timer::TimerSettings}}, input::{InputState, MouseInput}, render::Renderer, save, space::{Context, Contexted, Space}, state::AsyncState, ui::{Draw, FlowDirection, HasContext, Interact, button::simple::{NewSimpleButtonArgs, SimpleButton}, container::{Container, NewContainerArgs, container}, label::{self, Label, NewLabelArgs}, layout::{Layout, item}, slider::simple::{NewSimpleSliderArgs, SimpleSlider}, switch::labelled::LabelledSwitch}};

mod load_button;
mod timer;
mod online;

#[derive(Educe)]
#[educe(Default)]
pub struct StartDialog<T:Context> {
    #[educe(Default=layout())]
    layout: Layout<Items<T>>,
}

#[derive(Educe, HasContext)]
#[educe(Default)]
struct Items<T:Context> {
    #[educe(Default=LabelledSwitch::preset_off("Mode:", "Offline", "Online", STYLE).into())]
    online_switch: item!(LabelledSwitch<T>),
    #[educe(Default=LabelledSwitch::preset_off("Domain:", "Shared", "Separate", STYLE).into())]
    domain_switch: item!(LabelledSwitch<T>),
    #[educe(Default=LabelledSwitch::preset_off("Board size:", "Fixed", "Dynamic", STYLE).into())]
    board_size_switch: item!(LabelledSwitch<T>),
    #[educe(Default=Some(fixed_board_size()).into())]
    fixed_board_size: item!(Option<SimpleSlider<T>>),
    #[educe(Default=LabelledSwitch::preset_off("Timer:", "Off", "On", STYLE).into())]
    timer_switch: item!(LabelledSwitch<T>),
    timer_settings: item!(MaybeTimerSettings<T>),
    #[educe(Default=start_button().into())]
    start_button: item!(SimpleButton<'static, T>),
    online_settings: item!(MaybeOnlineSettings<T>),
    #[educe(Default=load_buttons().into())]
    load_buttons: item!(MaybeLoadButtons<T>),
    #[educe(Default=open_saves_directory_button().into())]
    open_saves_directory_button: item!(SimpleButton<'static, T>),
    #[educe(Default=open_config_file_button().into())]
    open_config_file_button: item!(SimpleButton<'static, T>),
}

type MaybeTimerSettings<T> = Option<Layout<TimerSettings<T>>>;
type MaybeOnlineSettings<T> = Option<OnlineSettings<T>>;
type MaybeLoadButtons<T> = Result<Layout<LoadButtons<T>>, Label<T>>;

#[derive(HasContext)]
struct LoadButtons<T:Context> {
    buttons: container!(LoadButton<T>),
    error: item!(Option<Label<T>>),
}

fn layout<T:Context>() -> Layout<Items<T>> {
    make_layout!(_:Items<T>, Point::new(50., 50.).wrapped(), horiz(20.) {
        $cont::vert(4., min: Size::new(300., 0.).wrapped()) {
            online_switch+i,
            $space(8.),
            domain_switch+i,
            $space(8.),
            board_size_switch+i,
            fixed_board_size+i,
            $space(8.),
            timer_switch+i,
            timer_settings+i,
            $space(16.),
            start_button+i,
        },
        online_settings+i,
        $cont::vert(20.) {
            load_buttons+i,
            open_saves_directory_button+i,
            open_config_file_button+i
        }
    })
}

fn fixed_board_size<T:Context>() -> SimpleSlider<T> {
    SimpleSlider::new(NewSimpleSliderArgs {
        line: Line::new(Point::ZERO, Point::new(220., 0.)).wrapped(),
        range: (1..=16).into(), value: 2, disabled: false, style: STYLE.into(),
        to_string: |v| v.to_string()
    })
}

fn start_button<T:Context>() -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Contexted::from_center_size(Point::ZERO.wrapped(), Size::new(100., 50.).wrapped()),
        text: "Start", style: STYLE.into(), disabled: false
    })
}

#[must_use]
fn load_buttons<T:Context>() -> MaybeLoadButtons<T> {
    match save::save_files() {
        Ok(files) => {

            let mut errors = 0;
            let items = LoadButtons {
                buttons: Container::new(NewContainerArgs {
                    items: files.into_iter().filter_map(|path|
                        match save::read_metadata(&path) {
                            Ok(metadata) => Some(LoadButton::new(path, metadata).into()),
                            Err(e) => { println!("{e:?}"); errors += 1; None }
                        }
                    ).collect(),
                    position: Point::ZERO.wrapped(), flow: FlowDirection::Vertical, spacing: 20.
                }),
                error: (errors > 0).then(|| Label::new(NewLabelArgs {
                    text: format!("+{errors} illegible save files"), position: Point::ZERO.wrapped(),
                    style: label::Style { text_color: STYLE.accent_decline_color, font_size: STYLE.small_font_size, ..STYLE.into() }, center: (false, false),
                })).into(),
            };
            Ok(make_layout!(items:LoadButtons<T>, _, vert(10.) {
                buttons+i, $cont::horiz(0.) { $space(20.), error }
            }))
        },
        Err(e) => Err(Label::new(NewLabelArgs {
            text: e.to_string(), position: Point::ZERO.wrapped(),
            style: label::Style { text_color: STYLE.accent_decline_color, ..STYLE.into() }, center: (false, false),
        }))
    }
}

fn open_saves_directory_button<T:Context>() -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Contexted::from_center_size(Point::ZERO.wrapped(), Size::new(200., 50.).wrapped()),
        text: "Open saves location", style: STYLE.into(), disabled: false
    })
}

fn open_config_file_button<T:Context>() -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Contexted::from_center_size(Point::ZERO.wrapped(), Size::new(200., 50.).wrapped()),
        text: "Open config file", style: STYLE.into(), disabled: false
    })
}

pub enum Outcome<'a> {
    New, LoadFromFile(&'a Path)
}

impl<T:Context> HasContext for StartDialog<T> {
    type Ctx = T;
}

impl<T:Context> Draw for StartDialog<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:T::State<'_>) {
        self.layout.draw(renderer, state);
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<vello::kurbo::Rect, T>> {
        self.layout.get_rect(renderer)
    }
}

impl<T:Context> Interact for StartDialog<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:<T as Context>::State<'_>) {
        self.layout.mouse_moved(input_state, state);
    }
}

impl<T:Context> StartDialog<T> {
    pub fn process(&mut self, async_state:&mut AsyncState) {
        if let Some(online) = self.layout.online_settings.as_mut() {
            online.process(async_state);
        }
    }

    pub fn mouse_input<'a>(&'a mut self, input:&mut MouseInput, async_state:&mut AsyncState) -> Option<Outcome<'a>> {
        if let Some(result) = self.layout.online_switch.mouse_input(input) {
            *self.layout.online_settings.deref_mut() = result.then(|| OnlineSettings::new(async_state));
        }
        if let Some(result) = self.layout.board_size_switch.mouse_input(input) {
            *self.layout.fixed_board_size.deref_mut() = (!result).then(|| fixed_board_size());
        }
        if let Some(slider) = self.layout.fixed_board_size.deref_mut() {
            slider.mouse_input(input);
        }
        if let Some(result) = self.layout.timer_switch.mouse_input(input) {
            *self.layout.timer_settings.deref_mut() = result.then(|| timer::timer_settings());
        }
        if let Some(timer_settings) = self.layout.timer_settings.deref_mut() {
            timer_settings.mouse_input(input);
        }
        if let Some(online_settings) = self.layout.online_settings.deref_mut() {
            online_settings.mouse_input(input, async_state);
        }

        self.layout.domain_switch.mouse_input(input);
        if self.layout.open_saves_directory_button.mouse_input(input) {
             if let Err(e) = save::open_saves_directory() {
                println!("{e:?}");
             }
        }
        if self.layout.open_config_file_button.mouse_input(input) {
             if let Err(e) = save::open_config_file() {
                println!("{e:?}");
             }
        }
        if self.layout.start_button.mouse_input(input) { Some(Outcome::New) }
        else if let Ok(buttons) = self.layout.load_buttons.as_mut() {
            'buttons: {
                for button in buttons.buttons.as_mut() {
                    if button.mouse_input(input) {
                        break 'buttons Some(Outcome::LoadFromFile(button.path()))
                    }
                }
                None
            }
        } else { None }
    }

    pub fn other_event(&mut self, event:&mut OtherEvent) {
        if let Some(online_settings) = self.layout.online_settings.deref_mut() {
            online_settings.other_event(event);
        }
    }

    pub fn fixed_size(&self) -> Option<usize> {
        self.layout.fixed_board_size.as_ref().map(|s| s.value())
    }

    pub fn seperate_domains(&self) -> bool {
        self.layout.domain_switch.value()
    }

    pub fn timer(&self) -> Option<Duration> {
        self.layout.timer_settings.as_ref().map(|t| t.timer())
    }
}

