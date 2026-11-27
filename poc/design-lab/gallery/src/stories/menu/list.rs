use gpui_kit::{AnyView, App, Context, IntoElement, Render, Role as Aria, Window, div, prelude::*, px};
use tweak_ui::{
    Text, tokens,
    widgets::{ListBox, Press, control, list_row, panel, text},
};

use crate::stories::{page, section, view};

const GAMES: [&str; 5] = ["Cyberpunk 2077", "Elden Ring", "Baldur's Gate 3", "Hades II", "Starfield"];

struct Lists(usize);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Lists(0))
}

impl Render for Lists {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let rows = GAMES.iter().enumerate().map(|(at, &game)| {
            let row = list_row(("game", at), at == self.0, cx).h(px(34.)).px(t.u(2.5)).child(text(Text::Body, game, cx));
            control(row, Aria::ListBoxOption, game, cx).on_activate(cx.listener(move |this, _, _, cx| {
                this.0 = at;
                cx.notify();
            }))
        });
        let list = ListBox::new(div().id("games").flex().flex_col().gap(px(2.)), "Games", Some(self.0)).rows(rows);
        page(cx).child(section("LIST BOX", cx).child(panel(cx).w(px(260.)).p(t.u(2.)).child(list)))
    }
}
