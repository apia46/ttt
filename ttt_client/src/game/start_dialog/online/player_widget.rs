use std::ops::DerefMut;

use educe::Educe;
use macros::{Draw, HasContext, Interact, make_layout};
use ttt_core::comm::{ClientKey, PlayerInfo};
use vello::kurbo::{Point, Rect, Size};

use crate::{game::STYLE, input::MouseInput, space::{Context, Space}, ui::{button::simple::{NewSimpleButtonArgs, SimpleButton}, label::Label, layout::{Layout, item}}};

#[derive(HasContext)]
pub struct PlayerWidget<T:Context> {
    label: item!(Label<T>),
    buttons: item!(PlayButtons<T>),
    key: ClientKey,
}

#[derive(HasContext, Draw, Interact)]
enum PlayButtons<T:Context> {
    Challenge(SimpleButton<'static, T>),
    Cancel(SimpleButton<'static, T>),
    Challenged(Layout<Choices<T>>),
    None,
}

pub fn player_widget_layout<T:Context>(you:ClientKey, player:&PlayerInfo) -> Layout<PlayerWidget<T>> {
    let mut name = player.name.clone();
    let buttons = if player.key == you {
        name += " (You)";
        PlayButtons::None
    } else {
        PlayButtons::Challenge(button("Challenge")).into()
    }.into();
    let widget = PlayerWidget {
        label: Label::preset(name, STYLE).into(),
        buttons, key: player.key
    };
    make_layout!(widget:PlayerWidget<T>, _, horiz(0.) {
        $cont::horiz(0., min:Size::new(140., 0.).wrapped()) {
            label,
        },
        buttons+i
    })
}

#[derive(Educe, HasContext)]
#[educe(Default)]
struct Choices<T:Context> {
    #[educe(Default=button("Accept").into())]
    accept: item!(SimpleButton<'static, T>),
    #[educe(Default=button("Decline").into())]
    decline: item!(SimpleButton<'static, T>),
}

fn choices_layout<T:Context>() -> Layout<Choices<T>> {
    make_layout!(_:Choices<T>, _, horiz(20.) { accept+i, decline+i })
}

fn button<T:Context>(text:&'static str) -> SimpleButton<'static, T> {
    SimpleButton::new(NewSimpleButtonArgs {
        rect: Rect::from_origin_size(Point::ZERO, Size::new(80., 30.)).wrapped(),
        text, style: STYLE.into(), disabled: false
    })
}

impl<T:Context> PlayerWidget<T> {
    // true for challenge/accept, false for cancel/decline
    pub fn mouse_input(&mut self, input:&mut MouseInput) -> Option<bool> {
        match self.buttons.deref_mut() {
            PlayButtons::Challenge(b) => b.mouse_input(input).then_some(true),
            PlayButtons::Cancel(b) => b.mouse_input(input).then_some(false),
            PlayButtons::Challenged(choices) => {
                if choices.accept.mouse_input(input) { Some(true) }
                else if choices.decline.mouse_input(input) { Some(false) }
                else { return None }
            },
            PlayButtons::None => None,
        }
    }

    pub fn challenged(&mut self) {
        *self.buttons = if matches!(*self.buttons, PlayButtons::Cancel(_)) {
            PlayButtons::None // await match start
        } else { PlayButtons::Challenged(choices_layout()) }
    }

    pub fn challenge(&mut self) {
        *self.buttons = if matches!(*self.buttons, PlayButtons::Challenged(_)) {
            PlayButtons::None // await match start
        } else { PlayButtons::Cancel(button("Cancel")) }
    }

    pub fn cancel(&mut self) {
        *self.buttons = PlayButtons::Challenge(button("Challenge"));
    }

    pub fn key(&self) -> ClientKey {
        self.key
    }
}

