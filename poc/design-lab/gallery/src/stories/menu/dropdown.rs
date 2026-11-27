use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*, px};
use tweak_ui::{
    Text, tokens,
    widgets::{Dropdown, MenuEvent, frame, text},
};

use crate::{
    icons::Icon,
    stories::{page, section, view},
};

const OPTIONS: [&str; 4] = ["Flat", "Subtle", "Glass", "Outline"];

struct Selects {
    current: usize,
    open: bool,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Selects { current: 0, open: false })
}

impl Render for Selects {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let trigger = |label| {
            frame(cx)
                .id("dropdown")
                .h(px(30.))
                .flex()
                .items_center()
                .justify_between()
                .px(t.u(2.5))
                .cursor_pointer()
                .child(text(Text::Field, label, cx))
                .child(Icon::ChevronDown.svg(11., t.color.text_3))
        };
        let this = cx.weak_entity();
        let select = Dropdown::new(trigger, "Surface", OPTIONS, self.current, move |event, _, cx| {
            this.update(cx, |this, cx| {
                match event {
                    MenuEvent::Pick(at) => this.current = at,
                    MenuEvent::Open(open) => this.open = open,
                }
                cx.notify();
            })
            .ok();
        })
        .open(self.open)
        .width(px(180.));
        page(cx).child(section("SELECT", cx).child(select))
    }
}
