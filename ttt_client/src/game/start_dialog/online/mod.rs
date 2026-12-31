use std::fmt::Display;

use anyhow::bail;
use educe::Educe;
use futures_util::{SinkExt, StreamExt, stream::SplitSink};
use macros::{HasContext, make_layout};
use replace_with::replace_with_or_abort;
use tokio::{net::TcpStream, task::JoinHandle};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite::{Error, Message}};
use ttt_core::comm::{ClientHello, ClientMessage, ServerHello};
use vello::kurbo::{Point, Rect, Size};

mod connected;
mod player_widget;

use crate::{app::OtherEvent, game::{STYLE, start_dialog::online::connected::Connected}, input::{InputState, MouseInput}, render::Renderer, save::CONFIG, space::{Context, Space}, state::AsyncState, ui::{Draw, Interact, button::simple::{NewSimpleButtonArgs, SimpleButton}, label::Label, layout::{Layout, item}}};

const MIN_SIZE:Size = Size::new(300., 0.);

#[derive(HasContext)]
pub enum OnlineSettings<T:Context> {
    Connecting(Layout<ConnectingSettings<T>>, JoinHandle<ConnectResult>),
    Connected(Connected<T>),
    Error(Layout<ErrorSettings<T>>),
}

pub struct Connection {
    sink: SplitSink<WebSocket, Message>,
    listener: JoinHandle<()>,
}

impl Connection {
    pub fn send(&mut self, message:ClientMessage, async_state:&mut AsyncState) -> Result<(), Error> {
        let bytes = postcard::to_stdvec(&message).unwrap().into();
        async_state.runtime.block_on(self.sink.send(Message::Binary(bytes)))
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.listener.abort();
    }
}

#[derive(Educe, HasContext)]
#[educe(Default)]
pub struct ConnectingSettings<T:Context> {
    #[educe(Default=Label::preset("Connecting to server...", STYLE).into())]
    label: item!(Label<T>),
}

fn connecting_settings<T:Context>() -> Layout<ConnectingSettings<T>> {
    make_layout!(_:ConnectingSettings<T>, _, vert(4., min: MIN_SIZE.wrapped()) { label })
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
    make_layout!(_:ErrorSettings<T>, _, vert(4., min: MIN_SIZE.wrapped()) { label, retry_button+i })
}

type WebSocket = WebSocketStream<MaybeTlsStream<TcpStream>>;
type ConnectResult = anyhow::Result<(WebSocket, ServerHello)>;

impl<T:Context> OnlineSettings<T> {
    pub fn new(async_state:&mut AsyncState) -> Self {
        let guard = async_state.runtime.enter();
        let config = async_state.rustls_config.clone();
        let handle = tokio::spawn(async {
            let (mut ws, _) = tokio_tungstenite::connect_async_tls_with_config(CONFIG.server_url.clone(), None, false, Some(tokio_tungstenite::Connector::Rustls(config))).await?;
            let bytes = postcard::to_stdvec(&ClientHello::CreateAccount)?;
            ws.send(Message::Binary(bytes.into())).await?;
            while let Some(Ok(message)) = ws.next().await {
                match message {
                    Message::Binary(bytes) => {
                        let hello = postcard::from_bytes(&*bytes).unwrap();
                        return Ok((ws, hello))
                    },
                    _ => {}
                }
            }
            bail!("Could not establish connection with server")
        });
        drop(guard);
        OnlineSettings::Connecting(connecting_settings(), handle)
    }

    pub fn mouse_input(&mut self, input:&mut MouseInput, async_state:&mut AsyncState) {
        match self {
            OnlineSettings::Connecting(..) => {},
            OnlineSettings::Connected(c) => {
                if let Err(e) = c.mouse_input(input, async_state) {
                    *self = OnlineSettings::error(e)
                }
            },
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
                            Ok((websocket,
                                    ServerHello::AccountCreated(you, reconnect_id)
                                    | ServerHello::ReconnectAttempted(Some((you, reconnect_id)))
                            )) => {
                                let guard = async_state.runtime.enter();
                                let (sink, mut source) = websocket.split();
                                let proxy = async_state.event_loop_proxy.clone();
                                let listener = tokio::spawn(async move {
                                    while let Some(Ok(message)) = source.next().await {
                                        match message {
                                            Message::Binary(bytes) => {
                                                let message = postcard::from_bytes(&*bytes).unwrap();
                                                proxy.send_event(OtherEvent::ServerMessage(message)).unwrap();
                                            },
                                            _ => {}
                                        }
                                    }
                                    proxy.send_event(OtherEvent::ConnectionClosed).unwrap();
                                });
                                drop(guard);
                                OnlineSettings::Connected(Connected::new(Connection { sink, listener }, you, reconnect_id))
                            },
                            Ok((_, ServerHello::ReconnectAttempted(None))) => {
                                OnlineSettings::error("Faild to reconnect")
                            },
                            Err(e) => {
                                OnlineSettings::error(e)
                            },
                        }
                    });
                }
            },
            OnlineSettings::Connected(..) => {},
            OnlineSettings::Error(..) => {},
        }
    }

    pub fn other_event(&mut self, event:&mut OtherEvent) {
        match self {
            OnlineSettings::Connecting(..) => {},
            OnlineSettings::Connected(c) => {
                match event {
                    OtherEvent::ConnectionClosed => { *self = OnlineSettings::error("Disconnected") },
                    OtherEvent::ServerMessage(..) => {
                        let event = std::mem::take(event);
                        let OtherEvent::ServerMessage(message) = event else { panic!() };
                        if let Err(e) = c.server_message(message) {
                            *self = OnlineSettings::error(format!("Server error: {e}"))
                        }
                    }
                    _ => {}
                }
            }
            OnlineSettings::Error(..) => {},
        }
    }

    pub fn error(e:impl Display) -> OnlineSettings<T> {
        let mut settings = error_settings();
        settings.label.text = format!("{e}");
        OnlineSettings::Error(settings)
    }
}

impl<T:Context> Draw for OnlineSettings<T> {
    fn draw(&mut self, renderer:&mut Renderer, state:<Self::Ctx as Context>::State<'_>) {
        match self {
            OnlineSettings::Connecting(l, ..) => l.draw(renderer, state),
            OnlineSettings::Connected(connected) => connected.draw(renderer, state),
            OnlineSettings::Error(l) => l.draw(renderer, state),
        }
    }

    fn get_rect(&mut self, renderer:&mut Renderer) -> Option<crate::space::Contexted<Rect, Self::Ctx>> {
        match self {
            OnlineSettings::Connecting(l, ..) => l.get_rect(renderer),
            OnlineSettings::Connected(connected, ..) => connected.get_rect(renderer),
            OnlineSettings::Error(l) => l.get_rect(renderer),
        }
    }
}

impl<T:Context> Interact for OnlineSettings<T> {
    fn mouse_moved(&mut self, input_state:&InputState, state:<Self::Ctx as Context>::State<'_>) {
        match self {
            OnlineSettings::Connecting(l, ..) => l.mouse_moved(input_state, state),
            OnlineSettings::Connected(connected, ..) => connected.mouse_moved(input_state, state),
            OnlineSettings::Error(l) => l.mouse_moved(input_state, state),
        }
    }
}
