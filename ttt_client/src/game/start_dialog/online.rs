use educe::Educe;
use futures_util::{StreamExt, stream::SplitSink};
use macros::{HasContext, make_layout};
use replace_with::replace_with_or_abort;
use tokio::{net::TcpStream, task::JoinHandle};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite::{Error, Message, handshake::client::Response}};
use vello::kurbo::{Point, Rect, Size};

use crate::{app::Event, game::STYLE, input::{InputState, MouseInput}, render::Renderer, space::{Context, Space}, state::AsyncState, ui::{Draw, Interact, button::simple::{NewSimpleButtonArgs, SimpleButton}, label::Label, layout::{Layout, item}}};

const MIN_SIZE:Size = Size::new(300., 0.);

#[derive(HasContext)]
pub enum OnlineSettings<T:Context> {
    Connecting(Layout<ConnectingSettings<T>>, JoinHandle<ConnectResult>),
    #[expect(unused)]
    Connected(Layout<ConnectedSettings<T>>, SplitSink<Connection, Message>, JoinHandle<()>),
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

type Connection = WebSocketStream<MaybeTlsStream<TcpStream>>;
type ConnectResult = Result<(Connection, Response), Error>;

impl<T:Context> OnlineSettings<T> {
    pub fn new(async_state:&mut AsyncState) -> Self {
        let guard = async_state.runtime.enter();
        let handle = tokio::spawn(tokio_tungstenite::connect_async("ws://127.0.0.1:8030"));
        drop(guard);
        OnlineSettings::Connecting(connecting_settings(), handle)
    }

    pub fn mouse_input(&mut self, input:&mut MouseInput, async_state:&mut AsyncState) {
        match self {
            OnlineSettings::Connecting(_, _) => {},
            OnlineSettings::Connected(_, _, _) => {},
            OnlineSettings::Error(l) => {
                if l.retry_button.mouse_input(input) {
                    *self = OnlineSettings::new(async_state)
                }
            }
        }
    }

    pub fn process(&mut self, async_state:&mut AsyncState) {
        match self {
            OnlineSettings::Connecting(_, handle) => {
                if handle.is_finished() {
                    replace_with_or_abort(self, |s| {
                        let OnlineSettings::Connecting(_, handle) = s else { panic!() };
                        let result = async_state.runtime.block_on(handle).unwrap();
                        match result {
                            Ok((websocket, _)) => {
                                let rt = async_state.runtime.enter();
                                let (sink, mut source) = websocket.split();
                                let proxy = async_state.event_loop_proxy.clone();
                                let task = tokio::spawn(async move {
                                    while let Some(msg) = source.next().await {
                                        proxy.send_event(Event::Hi(format!("{msg:?}"))).unwrap()
                                    }
                                });
                                drop(rt);
                                OnlineSettings::Connected(connected_settings(), sink, task)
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
            OnlineSettings::Connected(_, _, _) => {},
            OnlineSettings::Error(_) => {},
        }
    }
}

impl<T:Context> Draw for OnlineSettings<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:<Self::Ctx as Context>::State<'_>) {
        match self {
            OnlineSettings::Connecting(l, _) => l.draw(renderer, state),
            OnlineSettings::Connected(l, _, _) => l.draw(renderer, state),
            OnlineSettings::Error(l) => l.draw(renderer, state),
        }
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<crate::space::Contexted<Rect, Self::Ctx>> {
        match self {
            OnlineSettings::Connecting(l, _) => l.get_rect(renderer),
            OnlineSettings::Connected(l, _, _) => l.get_rect(renderer),
            OnlineSettings::Error(l) => l.get_rect(renderer),
        }
    }
}

impl<T:Context> Interact for OnlineSettings<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:<Self::Ctx as Context>::State<'_>) {
        match self {
            OnlineSettings::Connecting(l, _) => l.mouse_moved(input_state, state),
            OnlineSettings::Connected(l, _, _) => l.mouse_moved(input_state, state),
            OnlineSettings::Error(l) => l.mouse_moved(input_state, state),
        }
    }
}
