use educe::Educe;
use macros::{HasContext, make_layout};
use tokio_tungstenite::tungstenite::Error;
use ttt_core::comm::{ClientMessage, PlayerInfo, RoomCode, RoomInfo, ServerMessage};
use uuid::Uuid;
use vello::kurbo::{Line, Point, Rect, Size};

use crate::{game::{STYLE, start_dialog::online::{Connection, MIN_SIZE, player_widget::{self, PlayerWidget}}}, input::MouseInput, render::Renderer, space::{Context, Contexted, Space}, state::AsyncState, ui::{Draw, FlowDirection, Interact, button::simple::{NewSimpleButtonArgs, SimpleButton}, container::{Container, container}, label::Label, layout::{Layout, item}, slider::simple::{NewSimpleSliderArgs, SimpleSlider}}};

#[derive(HasContext)]
pub struct Connected<T:Context> {
    state: ConnectedState<T>,
    connection: Connection,
    you: PlayerInfo,
    reconnect_id: Uuid,
}

#[derive(HasContext)]
pub enum ConnectedState<T:Context> {
    Roomless(Layout<RoomlessItems<T>>, RoomCode),
    Roomful(Layout<RoomfulItems<T>>, RoomInfo),
}

#[derive(Educe, HasContext)]
#[educe(Default)]
pub struct RoomlessItems<T:Context> {
    #[educe(Default=button("Create Room").into())]
    create_room_button: item!(SimpleButton<'static, T>),
    #[educe(Default=Label::preset("I didn't want to implement\ntext input, so use these sliders\nto pick a room to join", STYLE).into())]
    apology_label: item!(Label<T>),
    #[educe(Default=digit_silder().into())]
    slider_e3: item!(SimpleSlider<T>),
    #[educe(Default=digit_silder().into())]
    slider_e2: item!(SimpleSlider<T>),
    #[educe(Default=digit_silder().into())]
    slider_e1: item!(SimpleSlider<T>),
    #[educe(Default=digit_silder().into())]
    slider_e0: item!(SimpleSlider<T>),
    #[educe(Default=button("Join Room").into())]
    join_room_button: item!(SimpleButton<'static, T>),
    room_not_found: item!(Option<Label<T>>),
}

fn digit_silder<T:Context>() -> SimpleSlider<T> {
    SimpleSlider::new(NewSimpleSliderArgs {
        line: Line::new(Point::ZERO, Point::new(200., 0.)).wrapped(),
        range: (0..=9).into(), value: 0, disabled: false, style: STYLE.into(),
        to_string: |v| v.to_string()
    })
}

fn roomless_layout<T:Context>() -> Layout<RoomlessItems<T>> {
    make_layout!(_:RoomlessItems<T>, _, vert(16., min:MIN_SIZE.wrapped()) {
        create_room_button+i,
        apology_label,
        slider_e3+i,
        slider_e2+i,
        slider_e1+i,
        slider_e0+i,
        $space(10.),
        join_room_button+i,
        room_not_found,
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
    #[educe(Default=Container::preset(FlowDirection::Vertical, 8.))]
    players: container!(Layout<PlayerWidget<T>>),
    #[educe(Default=button("Leave Room").into())]
    leave_room_button: item!(SimpleButton<'static, T>)
}

fn roomful_layout<T:Context>() -> Layout<RoomfulItems<T>> {
    make_layout!(_:RoomfulItems<T>, _, vert(4., min:MIN_SIZE.wrapped()) {
        label,
        players+i,
        $space(10.),
        leave_room_button+i,
    })
}

impl<T:Context> Connected<T> {
    pub fn new(connection:Connection, you:PlayerInfo, reconnect_id:Uuid) -> Self {
        Connected { state: ConnectedState::Roomless(roomless_layout(), RoomCode(0)).into(), connection, you, reconnect_id }
    }

    pub fn mouse_input(&mut self, input:&mut MouseInput, async_state:&mut AsyncState) -> Result<(), Error> {
        match &mut self.state {
            ConnectedState::Roomless(l, code) => {
                if l.create_room_button.mouse_input(input) {
                    return self.connection.send(ClientMessage::CreateRoom, async_state);
                }
                l.slider_e3.mouse_input(input);
                l.slider_e2.mouse_input(input);
                l.slider_e1.mouse_input(input);
                l.slider_e0.mouse_input(input);
                if l.join_room_button.mouse_input(input) {
                    return self.connection.send(ClientMessage::JoinRoom(*code), async_state);
                }
            }
            ConnectedState::Roomful(l, ..) => {
                if l.leave_room_button.mouse_input(input) {
                    return self.connection.send(ClientMessage::LeaveRoom, async_state);
                }
                for player in &mut l.players {
                    if let Some(what) = player.mouse_input(input) {
                        return self.connection.send(
                            ClientMessage::Challenge(player.key(), what),
                            async_state
                        )
                    }
                }
            },
        }
        Ok(())
    }

    pub fn server_message(&mut self, message:ServerMessage) -> Result<(), String> {
        println!("{message:?}");
        match message {
            ServerMessage::Error(e) => return Err(e),
            ServerMessage::RoomCreated(info)
            | ServerMessage::RoomJoinAttempted(Some(info)) => {
                self.state = ConnectedState::Roomful(roomful_layout(), info);
                self.update_room();
            },
            ServerMessage::RoomJoinAttempted(None) => {
                if let ConnectedState::Roomless(layout, RoomCode(code)) = &mut self.state {
                    layout.room_not_found = Some(Label::preset(format!("Room {code:04} not found"), STYLE)).into();
                }
            },
            ServerMessage::LeftRoom => {
                self.state = ConnectedState::Roomless(roomless_layout(), RoomCode(0));
            },
            ServerMessage::RoomUpdate(info) => {
                if let ConnectedState::Roomful(_, room_info) = &mut self.state {
                    *room_info = info;
                    self.update_room();
                }
            },
            ServerMessage::Challenged(who, what) => {
                if let ConnectedState::Roomful(l, _) = &mut self.state
                && let Some(widget) = l.players.iter_mut().find(|widget| widget.key() == who) {
                    if what { widget.challenge(); }
                    else { widget.cancel(); }
                }
            },
            ServerMessage::ChallengedBy(who, what) => {
                if let ConnectedState::Roomful(l, _) = &mut self.state
                && let Some(widget) = l.players.iter_mut().find(|widget| widget.key() == who) {
                    if what { widget.challenged(); }
                    else { widget.cancel(); }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn update_room(&mut self) {
        if let ConnectedState::Roomful(layout, room_info) = &mut self.state {
            let code = room_info.code.0;
            layout.label.text = format!("Room Code: {code:04}\nPlayers:");
            let players = layout.players.as_mut();
            players.clear();
            players.extend(room_info.players.iter().map(|p| {
                player_widget::player_widget_layout(self.you.key, p).into()
            }));
        }
    }
}

impl<T:Context> Draw for Connected<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:<Self::Ctx as Context>::State<'_>) {
        match &mut self.state {
            ConnectedState::Roomless(l, ..) => l.draw(renderer, state),
            ConnectedState::Roomful(l, ..) => l.draw(renderer, state),
        }
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<Contexted<Rect, Self::Ctx>> {
        match &mut self.state {
            ConnectedState::Roomless(l, ..) => l.get_rect(renderer),
            ConnectedState::Roomful(l, ..) => l.get_rect(renderer),
        }
    }
}

impl<T:Context> Interact for Connected<T> {
    fn mouse_moved(&mut self, input_state:&crate::input::InputState, state:<Self::Ctx as Context>::State<'_>) {
        match &mut self.state {
            ConnectedState::Roomless(l, code) => {
                l.mouse_moved(input_state, state);
                let new_code = RoomCode((l.slider_e3.value() * 1000 + l.slider_e2.value() * 100 + l.slider_e1.value() * 10 + l.slider_e0.value()) as u32);
                if *code != new_code {
                    *code = new_code;
                    l.room_not_found = None.into();
                }
            },
            ConnectedState::Roomful(l, ..) => l.mouse_moved(input_state, state),
        }
    }
}

