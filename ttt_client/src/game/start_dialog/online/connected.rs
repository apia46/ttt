use educe::Educe;
use macros::{HasContext, make_layout};
use tokio_tungstenite::tungstenite::Error;
use ttt_core::comm::{ClientMessage, RoomInfo, ServerMessage};
use vello::kurbo::{Point, Rect, Size};

use crate::{game::{STYLE, start_dialog::online::{Connection, MIN_SIZE}}, input::MouseInput, render::Renderer, space::{Context, Contexted, Space}, state::AsyncState, ui::{Draw, Interact, button::simple::{NewSimpleButtonArgs, SimpleButton}, label::Label, layout::{Layout, item}}};

#[derive(HasContext)]
pub struct Connected<T:Context> {
    state: ConnectedState<T>,
    connection: Connection,
}

#[derive(HasContext)]
pub enum ConnectedState<T:Context> {
    Roomless(Layout<RoomlessItems<T>>),
    Roomful(Layout<RoomfulItems<T>>, RoomInfo),
}

#[derive(Educe, HasContext)]
#[educe(Default)]
pub struct RoomlessItems<T:Context> {
    #[educe(Default=button("Create Room").into())]
    create_room_button: item!(SimpleButton<'static, T>),
    #[educe(Default=button("Join Room").into())]
    join_room_button: item!(SimpleButton<'static, T>),
}

fn roomless_layout<T:Context>() -> Layout<RoomlessItems<T>> {
    make_layout!(_:RoomlessItems<T>, Point::ZERO.wrapped(), horiz(16., min:MIN_SIZE.wrapped()) {
        create_room_button+i,
        join_room_button+i,
    })
}

fn button<T:Context>(text:&'static str) -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Rect::from_origin_size(Point::ZERO, Size::new(100., 50.)).wrapped(),
        text, style: STYLE.into(), disabled: false
    })
}

#[derive(Educe, HasContext)]
#[educe(Default)]
pub struct RoomfulItems<T:Context> {
    #[educe(Default=Label::preset("", STYLE).into())]
    label: item!(Label<T>),
    #[educe(Default=button("Leave Room").into())]
    leave_room_button: item!(SimpleButton<'static, T>)
}

fn roomful_layout<T:Context>() -> Layout<RoomfulItems<T>> {
    make_layout!(_:RoomfulItems<T>, Point::ZERO.wrapped(), vert(4., min:MIN_SIZE.wrapped()) {
        label,
        leave_room_button+i,
    })
}

impl<T:Context> Connected<T> {
    pub fn new(connection:Connection) -> Self {
        Connected { state: ConnectedState::Roomless(roomless_layout()).into(), connection }
    }

    pub fn mouse_input(&mut self, input:&mut MouseInput, async_state:&mut AsyncState) -> Result<(), Error> {
        match &mut self.state {
            ConnectedState::Roomless(l) => {
                if l.create_room_button.mouse_input(input) {
                    return self.connection.send(ClientMessage::NewRoom, async_state);
                }
            }
            ConnectedState::Roomful(l, ..) => {
                if l.leave_room_button.mouse_input(input) {
                    return self.connection.send(ClientMessage::LeaveRoom, async_state);
                }
            },
        }
        Ok(())
    }

    pub fn server_message(&mut self, message:ServerMessage) -> Result<(), String> {
        match message {
            ServerMessage::RoomCreated(info) => {
                self.state = ConnectedState::Roomful(roomful_layout(), info);
                self.update_room();
            },
            ServerMessage::LeftRoom => {
                self.state = ConnectedState::Roomless(roomless_layout());
            }
            ServerMessage::Error(e) => return Err(e)
        }
        Ok(())
    }

    fn update_room(&mut self) {
        if let ConnectedState::Roomful(layout, room_info) = &mut self.state {
            let code = room_info.code.0;
            layout.label.text = format!("Code: {code:04}")
        }
    }
}

impl<T:Context> Draw for Connected<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:<Self::Ctx as Context>::State<'_>) {
        match &mut self.state {
            ConnectedState::Roomless(l) => l.draw(renderer, state),
            ConnectedState::Roomful(l, ..) => l.draw(renderer, state),
        }
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, Self::Ctx>> {
        match &mut self.state {
            ConnectedState::Roomless(l) => l.get_rect(renderer),
            ConnectedState::Roomful(l, ..) => l.get_rect(renderer),
        }
    }
}

impl<T:Context> Interact for Connected<T> {
    fn mouse_moved(&mut self, input_state:&crate::input::InputState, state:<Self::Ctx as Context>::State<'_>) {
        match &mut self.state {
            ConnectedState::Roomless(l) => l.mouse_moved(input_state, state),
            ConnectedState::Roomful(l, ..) => l.mouse_moved(input_state, state),
        }
    }
}

