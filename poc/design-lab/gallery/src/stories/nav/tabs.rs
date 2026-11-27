use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*};
use tweak_ui::widgets::{hint, tabs};

use crate::stories::{page, section, setter, view};

const PAGES: [&str; 3] = ["Mods", "Hotkeys", "About"];

struct Pages(usize);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Pages(0))
}

impl Render for Pages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page(cx).child(
            section("TABS", cx)
                .child(tabs("pages", "Pages", PAGES, self.0, setter(cx, |this: &mut Self, at| this.0 = at)))
                .child(hint(format!("The {} page: the panel is the caller's, by the current index.", PAGES[self.0].to_lowercase()), cx)),
        )
    }
}
