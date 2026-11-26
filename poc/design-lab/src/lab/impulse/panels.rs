//! The panels over the mods: the map's (none linked here) and the session's clock.

use gpui_kit::{Context, Div, FontWeight, SharedString, div, prelude::*, px, relative};

use super::{ImpulseScreen, data::CHEATS, square};
use crate::{
    design::{
        Role, Text, tokens,
        widgets::{Size, Variant, brackets, button, panel, text},
    },
    lab::icons::Icon,
};

const MAP_HEIGHT: f32 = 204.;
const SESSION_WIDTH: f32 = 300.;

impl ImpulseScreen {
    pub(super) fn map_panel(&self, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let c = t.color;
        panel(cx)
            .relative()
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(34.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .pl(t.u(3.))
                    .pr(t.u(1.5))
                    .border_b_1()
                    .border_color(c.stroke_1)
                    .child(
                        div()
                            .flex()
                            .gap(t.u(1.5))
                            .text_color(c.text_2)
                            .child(text(Text::Eyebrow, "Map", cx))
                            .child(text(Text::Eyebrow, "/", cx).text_color(c.text_4))
                            .child(text(Text::Eyebrow, "-", cx)),
                    )
                    .child(Icon::Expand.svg(13., c.text_4).mr(t.u(1.5))),
            )
            .child(
                div()
                    .h(px(MAP_HEIGHT))
                    .p(t.u(4.))
                    .flex()
                    .flex_col()
                    .gap(t.u(3.5))
                    .items_center()
                    .justify_center()
                    .text_center()
                    .child(text(Text::Meta, "No interactive map for this game", cx).text_color(c.text_3))
                    .child(button("map-link", "Link a map", Variant::Outline, Role::Neutral, Size::Sm, cx)),
            )
            .children(brackets(cx))
    }

    /// The live run's clock, or the last run's, over the active count and the hotkeys' scope.
    pub(super) fn session_panel(&self, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let c = t.color;
        let elapsed = self.live.filter(|_| self.running()).map_or(0, |(_, since)| since.elapsed().as_secs());
        let clock = format!("{:02}:{:02}:{:02}", elapsed / 3600, elapsed / 60 % 60, elapsed % 60);
        let active: SharedString = match self.running() {
            true => format!("{:02}", self.active()).into(),
            false => "-".into(),
        };
        let stat = |name: &'static str| {
            div().h(px(40.)).flex().items_center().justify_between().border_t_1().border_color(c.stroke_1).child(text(
                Text::Eyebrow,
                name,
                cx,
            ))
        };
        panel(cx)
            .w(px(SESSION_WIDTH))
            .flex_none()
            .flex()
            .flex_col()
            .justify_between()
            .px(t.u(4.))
            .pt(t.u(3.5))
            .pb(t.u(1.5))
            .child(div().flex().flex_col().child(text(Text::Eyebrow, "Session", cx).text_color(c.text_3)).child(
                text(Text::Figure, clock, cx).line_height(relative(1.15)).mt(t.u(1.5)).mb(t.u(2.5)).text_color(if self.running() {
                    c.text_1
                } else {
                    c.text_4
                }),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .text_color(c.text_3)
                    .child(
                        stat("Active").child(
                            div()
                                .flex()
                                .gap(t.u(2.))
                                .child(text(Text::Field, active, cx).text_color(if self.running() { c.accent.ink } else { c.text_3 }))
                                .child(text(Text::Field, format!("/ {}", CHEATS.len()), cx).text_color(c.text_3)),
                        ),
                    )
                    .child(stat("Hotkeys").child(div().flex().items_center().gap(t.u(2.)).child(square(7., c.accent.base, cx)).child(
                        text(Text::Label, "In game", cx).text_size(t.text(12.)).font_weight(FontWeight::BOLD).text_color(c.text_1),
                    ))),
            )
    }
}
