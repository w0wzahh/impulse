use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*, px};
use tweak_ui::{
    Role,
    widgets::{badge, hint, tabs},
};

use crate::stories::{page, section, setter, view};

const PAGES: [&str; 3] = ["Mods", "Hotkeys", "About"];
const SECTIONS: [&str; 4] = ["Appearance", "Language", "Updates", "About"];

struct Pages {
    top: usize,
    rail: usize,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Pages { top: 0, rail: 0 })
}

impl Render for Pages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rail = tabs("rail", "Settings", SECTIONS, self.rail, setter(cx, |this: &mut Self, at| this.rail = at))
            .vertical()
            .w(px(200.))
            .badge(2, "1 update", badge("1", Role::Accent, cx));
        page(cx)
            .child(
                section("TABS", cx).child(tabs("pages", "Pages", PAGES, self.top, setter(cx, |this: &mut Self, at| this.top = at))).child(
                    hint(format!("The {} page: the panel is the caller's, by the current index.", PAGES[self.top].to_lowercase()), cx),
                ),
            )
            .child(
                section("RAIL", cx)
                    .child(rail)
                    .child(hint("Down the side: Up and Down pick, and a tab may end with a badge, which assistive tech reads too.", cx)),
            )
    }
}
