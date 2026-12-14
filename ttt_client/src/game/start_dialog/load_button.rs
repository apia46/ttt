use std::path::{Path, PathBuf};

use macros::make_layout;
use vello::kurbo::{Point, Rect, Size};

use crate::{game::STYLE, input::MouseInput, save::Metadata, space::{Context, Contexted, Space}, ui::{Draw, HasContext, Interact, button::simple::{NewSimpleButtonArgs, SimpleButton}, label::{self, Label, NewLabelArgs}, layout::{Layout, item}}, util::format_timestamp};

pub struct LoadButton<T:Context> {
    layout:Layout<Items<T>>,
    path: PathBuf,
}

pub struct Items<T:Context> {
    label: item!(Label<T>),
    label_info: item!(Label<T>),
    button: item!(SimpleButton<'static, T>),
}

impl<T:Context> HasContext for LoadButton<T> {
    type Ctx = T;
}

impl<T:Context> HasContext for Items<T> {
    type Ctx = T;
}

impl<T:Context> LoadButton<T> {
    pub fn new(path:PathBuf, metadata:Metadata) -> Self {
        let Metadata { start_time, save_time, layers, dynamic_board_size, turns } = metadata;
        let start_time = format_timestamp(start_time, "%Y-%m-%d %R");
        let save_time = format_timestamp(save_time, "%Y-%m-%d %R");
        let board_size = if dynamic_board_size { format!("{layers}+") } else { format!("{layers}") };
        let items = Items {
            label: Label::new(NewLabelArgs {
                text: path.file_name().unwrap().to_string_lossy().to_string(),
                position: Point::ZERO.wrapped(), style: STYLE.into(),
                center: (false, false)
            }).into(),
            label_info: Label::new(NewLabelArgs {
                text: format!("started: {start_time}, last saved: {save_time}\n{board_size} layers, {turns} turns"),
                position: Point::ZERO.wrapped(), style: label::Style { font_size: STYLE.small_font_size, ..STYLE.into() },
                center: (false, false)
            }).into(),
            button: SimpleButton::new(NewSimpleButtonArgs {
                rect: Contexted::from_origin_size(Point::ZERO.wrapped(), Size::new(50., 50.).wrapped()),
                text: "Load", style: STYLE.into(), disabled: false
            }).into(),
        };
        LoadButton {
            layout: make_layout!(items:Items<T>, Point::new(0., 0.).wrapped(), horiz(20.) {
                $cont::vert(4.) { label, label_info },
                button+i
            }),
            path
        }
    }

    pub fn mouse_input(&mut self, input:&mut MouseInput) -> bool {
        self.layout.button.mouse_input(input)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl<T:Context> Draw for LoadButton<T> {
    fn get_rect(&mut self, renderer:&mut crate::render::Renderer) -> Option<Contexted<Rect, Self::Ctx>> {
        self.layout.get_rect(renderer)
    }

    fn draw(&mut self, renderer:&mut crate::render::Renderer, state:<Self::Ctx as Context>::State<'_>) {
        self.layout.draw(renderer, state);
    }
}

impl<T:Context> Interact for LoadButton<T> {
    fn mouse_moved(&mut self, input_state:&crate::input::InputState, state:<Self::Ctx as Context>::State<'_>) {
        self.layout.mouse_moved(input_state, state);
    }
}

