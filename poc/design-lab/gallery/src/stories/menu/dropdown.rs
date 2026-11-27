use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*, px};
use tweak_ui::widgets::{Dropdown, MenuEvent};

use crate::{
    faces::select_face,
    stories::{page, section, setter, view},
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
        let on_event = setter(cx, |this: &mut Self, event| match event {
            MenuEvent::Pick(at) => (this.current, this.open) = (at, false),
            MenuEvent::Open(open) => this.open = open,
        });
        let select = Dropdown::new(|label| select_face("dropdown", label, cx), "Surface", OPTIONS, self.current, on_event)
            .open(self.open)
            .width(px(180.));
        page(cx).child(section("SELECT", cx).child(select))
    }
}
