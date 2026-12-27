use educe::Educe;
use either::Either;
use macros::{HasContext, make_layout};
use ttt_core::comm::{ClientKey, PlayerInfo};
use vello::kurbo::{Point, Rect, Size};

use crate::{game::STYLE, space::{Context, Space}, ui::{button::simple::{NewSimpleButtonArgs, SimpleButton}, label::Label, layout::{Layout, item}}};

#[derive(Educe, HasContext)]
#[educe(Default)]
pub struct PlayerWidget<T:Context> {
    #[educe(Default=Label::preset("", STYLE).into())]
    label: item!(Label<T>),
    buttons: item!(Option<PlayButtons<T>>),
}

type PlayButtons<T> = Either<SimpleButton<'static, T>, Layout<Choices<T>>>;

pub fn player_widget_layout<T:Context>(you:Option<ClientKey>, player:&PlayerInfo) -> Layout<PlayerWidget<T>> {
    let mut widget = PlayerWidget::default();
    let mut name = player.name.clone();
    if let Some(you) = you {
        if player.key == you { name += " (You)"; }
        else { widget.buttons = Some(challenge_button()).into(); }
    }
    widget.label.text = name;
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

fn challenge_button<T:Context>() -> PlayButtons<T> { Either::Left(button("Challenge")) }

