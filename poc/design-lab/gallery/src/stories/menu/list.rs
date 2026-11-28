use gpui_kit::{
    AnyView, App, AppContext, Context, Entity, IntoElement, Render, ScrollHandle, Subscription, Window,
    component::input::{InputEvent, InputState},
    div,
    prelude::*,
    px,
};
use tweak_ui::{
    Text, tokens,
    widgets::{ListBox, Press, drives, hint, list_option, panel, text},
};

use crate::stories::{page, section, setter, text_box, view};

const GAMES: [&str; 5] = ["Cyberpunk 2077", "Elden Ring", "Baldur's Gate 3", "Hades II", "Starfield"];

struct Lists {
    pick: usize,
    query: Entity<InputState>,
    active: usize,
    found: Option<&'static str>,
    scroll: ScrollHandle,
    _typed: Subscription,
}

pub fn make(window: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |cx| {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("search a game"));
        let _typed = cx.subscribe_in(&query, window, |this: &mut Lists, _, event: &InputEvent, _, cx| {
            match event {
                InputEvent::Change => this.active = 0,
                InputEvent::PressEnter { .. } => this.found = this.shown(cx).get(this.active).copied(),
                _ => return,
            }
            cx.notify();
        });
        Lists { pick: 0, query, active: 0, found: None, scroll: ScrollHandle::new(), _typed }
    })
}

impl Lists {
    /// The games the query is in, in their order.
    fn shown(&self, cx: &App) -> Vec<&'static str> {
        let query = self.query.read(cx).value().to_lowercase();
        GAMES.iter().copied().filter(|game| game.to_lowercase().contains(&query)).collect()
    }
}

impl Render for Lists {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let rows = GAMES.iter().enumerate().map(|(at, &game)| {
            list_option(("game", at), game, at == self.pick, cx).h(px(34.)).px(t.u(2.5)).child(text(Text::Body, game, cx)).on_activate(
                cx.listener(move |this, _, _, cx| {
                    this.pick = at;
                    cx.notify();
                }),
            )
        });
        let list = ListBox::new(div().id("games").flex().flex_col().gap(px(2.)), "Games", Some(self.pick)).rows(rows);

        let shown = self.shown(cx);
        let found = shown.iter().enumerate().map(|(at, &game)| {
            list_option(("found", at), game, at == self.active, cx).h(px(34.)).px(t.u(2.5)).child(text(Text::Body, game, cx))
        });
        let results = div().id("found").max_h(px(120.)).overflow_y_scroll().track_scroll(&self.scroll).flex().flex_col().gap(px(2.));
        let results = ListBox::new(results, "Found", Some(self.active)).driven().rows(found);
        let field = drives(div().child(text_box(&self.query, "Search", false, cx)), shown.len(), self.active, Some(self.scroll.clone()), {
            let set = setter(cx, |this: &mut Self, at| this.active = at);
            move |at, window, cx| set(at, window, cx)
        });
        page(cx).child(section("LIST BOX", cx).child(panel(cx).w(px(260.)).p(t.u(2.)).child(list))).child(
            section("DRIVEN BY A FIELD", cx).child(field).child(panel(cx).w(px(280.)).p(t.u(2.)).child(results)).child(hint(
                match self.found {
                    Some(game) => format!("Picked {game}."),
                    None => "Up and Down move the row, and wrap; the focus stays in the field; Enter picks.".into(),
                },
                cx,
            )),
        )
    }
}
