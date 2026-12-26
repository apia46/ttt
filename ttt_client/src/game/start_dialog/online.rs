use std::{net::TcpStream, thread::JoinHandle};

use educe::Educe;
use macros::{HasContext, make_layout};
use replace_with::replace_with_or_abort;
use tungstenite::{WebSocket, handshake::client::Response, stream::MaybeTlsStream};
use vello::kurbo::{Point, Rect, Size};

use crate::{game::STYLE, input::{InputState, MouseInput}, render::Renderer, space::{Context, Space}, ui::{Draw, Interact, button::simple::{NewSimpleButtonArgs, SimpleButton}, label::{Label, NewLabelArgs}, layout::{Layout, item}}};

const MIN_SIZE:Size = Size::new(300., 0.);

#[derive(HasContext)]
pub enum OnlineSettings<T:Context> {
    Connecting(Layout<ConnectingSettings<T>>, JoinHandle<ConnectResult>),
    Connected(Layout<ConnectedSettings<T>>, Connection),
    Error(Layout<ErrorSettings<T>>),
}

#[derive(Educe, HasContext)]
#[educe(Default)]
pub struct ConnectingSettings<T:Context> {
    #[educe(Default=Label::preset("Connecting to server...", STYLE).into())]
    label: item!(Label<T>),
}

fn connecting_settings<T:Context>() -> Layout<ConnectingSettings<T>> {
    make_layout!(_:ConnectingSettings<T>, Point::ZERO.wrapped(), vert(4., min: MIN_SIZE.wrapped()) { label })
}

#[derive(Educe, HasContext)]
#[educe(Default)]
pub struct ConnectedSettings<T:Context> {
    #[educe(Default=Label::preset("Connected", STYLE).into())]
    connected_label: item!(Label<T>),
}

fn connected_settings<T:Context>() -> Layout<ConnectedSettings<T>> {
    make_layout!(_:ConnectedSettings<T>, Point::ZERO.wrapped(), vert(4., min: MIN_SIZE.wrapped()) { connected_label })
}

#[derive(Educe, HasContext)]
#[educe(Default)]
pub struct ErrorSettings<T:Context> {
    #[educe(Default=Label::preset("Error connecting to server", STYLE).into())]
    label: item!(Label<T>),
    #[educe(Default=retry_button().into())]
    retry_button: item!(SimpleButton<'static, T>),
}

fn retry_button<T:Context>() -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Rect::from_origin_size(Point::ZERO, Size::new(100., 50.)).wrapped(),
        text: "Retry", style: STYLE.into(), disabled: false
    })
}

fn error_settings<T:Context>() -> Layout<ErrorSettings<T>> {
    make_layout!(_:ErrorSettings<T>, Point::ZERO.wrapped(), vert(4., min: MIN_SIZE.wrapped()) { label, retry_button+i })
}

type Connection = WebSocket<MaybeTlsStream<TcpStream>>;
type ConnectResult = tungstenite::Result<(Connection, Response)>;

impl<T:Context> OnlineSettings<T> {
    pub fn new() -> Self {
        OnlineSettings::Connecting(connecting_settings(), std::thread::spawn(|| {
            tungstenite::connect("ws://127.0.0.1:8030")
        }))
    }

    pub fn mouse_input(&mut self, input:&mut MouseInput) {
        match self {
            OnlineSettings::Connecting(_, _) => {},
            OnlineSettings::Connected(_, _) => {},
            OnlineSettings::Error(l) => {
                if l.retry_button.mouse_input(input) {
                    *self = OnlineSettings::new()
                }
            }
        }
    }

    pub fn process(&mut self) {
        match self {
            OnlineSettings::Connecting(_, handle) => {
                if handle.is_finished() {
                    replace_with_or_abort(self, |s| {
                        let OnlineSettings::Connecting(_, handle) = s else { panic!() };
                        let result = handle.join().unwrap();
                        match result {
                            Ok(connection) => {
                                OnlineSettings::Connected(connected_settings(), connection.0)
                            },
                            Err(e) => {
                                println!("{e}");
                                let mut settings = error_settings();
                                settings.label.text = format!("{e}");
                                OnlineSettings::Error(settings)
                            },
                        }
                    });
                }
            },
            OnlineSettings::Connected(_, _) => {},
            OnlineSettings::Error(_) => {},
        }
    }
}

impl<T:Context> Draw for OnlineSettings<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:<Self::Ctx as Context>::State<'_>) {
        match self {
            OnlineSettings::Connecting(l, _) => l.draw(renderer, state),
            OnlineSettings::Connected(l, _) => l.draw(renderer, state),
            OnlineSettings::Error(l) => l.draw(renderer, state),
        }
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<crate::space::Contexted<Rect, Self::Ctx>> {
        match self {
            OnlineSettings::Connecting(l, _) => l.get_rect(renderer),
            OnlineSettings::Connected(l, _) => l.get_rect(renderer),
            OnlineSettings::Error(l) => l.get_rect(renderer),
        }
    }
}

impl<T:Context> Interact for OnlineSettings<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:<Self::Ctx as Context>::State<'_>) {
        match self {
            OnlineSettings::Connecting(l, _) => l.mouse_moved(input_state, state),
            OnlineSettings::Connected(l, _) => l.mouse_moved(input_state, state),
            OnlineSettings::Error(l) => l.mouse_moved(input_state, state),
        }
    }
}
