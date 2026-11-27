//! The title bar: the brand, the search, the remote panel, the account (the lab's gear opens the tweaks), the
//! window's buttons.

use gpui_kit::{Context, Div, FontWeight, IntoElement, Stateful, TextTransform, div, prelude::*, px};

use super::{ImpulseScreen, square};
use crate::{
    design::{
        Radius, Text,
        widgets::{Edge, Press, anchor, bar, frame, icon_button, keycap, text},
    },
    lab::{icons::Icon, tours},
};

impl ImpulseScreen {
    pub(super) fn header(&self, cx: &Context<Self>) -> impl IntoElement {
        let t = crate::design::tokens(cx);
        let c = t.color;
        let tweaks = self.tweaks.clone();
        let brand = div()
            .font_family(t.font().clone())
            .text_size(t.text(16.))
            .font_weight(FontWeight::BOLD)
            .letter_spacing(0.22)
            .text_transform(TextTransform::Uppercase)
            .text_color(c.text_1)
            .child("Impulse");
        let search = frame(cx)
            .id("search")
            .w(px(380.))
            .min_w(px(220.))
            .h(px(34.))
            .pl(t.u(3.))
            .pr(t.u(2.))
            .flex()
            .items_center()
            .gap(t.u(2.5))
            .cursor_pointer()
            .text_color(c.text_3)
            .child(text(Text::Field, ">", cx).font_weight(FontWeight::BOLD).text_color(c.accent.ink))
            .child(text(Text::Field, "search 3,654 trainers", cx).flex_1())
            .child(keycap("search-key", "Ctrl K", cx).flex_none());
        let account = tool("settings", "Settings", Icon::Settings, cx)
            .gap(t.u(2.5))
            .on_press(move |_, window, cx| tweaks(window, cx))
            .child(text(Text::Body, "Player", cx).text_size(t.text(13.)).font_weight(FontWeight::SEMIBOLD).text_color(c.text_1));
        let caption = |id, name, glyph: Icon| icon_button(id, name, glyph.svg(12., c.text_3), 12., cx).w(px(44.)).h_full().rounded_none();
        bar(Edge::Bottom, cx)
            .size_full()
            .flex()
            .items_center()
            .pl(t.u(5.))
            .gap(t.u(7.))
            .child(div().flex().items_center().gap(t.u(2.5)).child(square(9., c.accent.base, cx)).child(brand))
            .child(search)
            .child(div().flex_1())
            .child(
                div()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap(t.u(3.5))
                    .child(tool("remote", "Remote panel", Icon::Phone, cx).gap(t.u(1.75)).child(square(6., c.accent.base, cx)))
                    .child(anchor(tours::anchor::TWEAKS, account))
                    .child(
                        div()
                            .h_full()
                            .flex()
                            .child(caption("minimize", "Minimize", Icon::WinMin))
                            .child(caption("maximize", "Maximize", Icon::WinMax))
                            .child(caption("close", "Close", Icon::Close)),
                    ),
            )
    }
}

/// A title bar button: its glyph lights on hover; the caller adds the rest.
fn tool(id: &'static str, name: &'static str, glyph: Icon, cx: &Context<ImpulseScreen>) -> Stateful<Div> {
    let t = crate::design::tokens(cx);
    icon_button(id, name, glyph.svg(16., t.color.text_3), 34., cx).w_auto().px(t.u(2.25)).rounded(t.radius(Radius::Base))
}
