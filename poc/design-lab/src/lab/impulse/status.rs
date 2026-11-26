//! The status bar: the project's links, the run, the log and the hotkeys' state, the version.

use gpui_kit::{Context, IntoElement, div, prelude::*, px};

use super::{
    ImpulseScreen,
    data::{CHEATS, GAMES},
    square,
};
use crate::{
    design::{
        Text, tokens,
        widgets::{Edge, bar, icon_button, text},
    },
    lab::icons::Icon,
};

impl ImpulseScreen {
    pub(super) fn status(&self, cx: &Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let c = t.color;
        let link = |id: &'static str, name: &'static str, glyph: Icon, color| icon_button(id, name, glyph.svg(13., color), 22., cx);
        let links = div()
            .flex()
            .items_center()
            .gap(px(2.))
            .child(link("github", "GitHub", Icon::Github, c.text_3))
            .child(link("discord", "Discord", Icon::Discord, c.text_3))
            .child(link("bug", "Report a bug", Icon::Bug, c.text_3))
            .child(link("support", "Support", Icon::Coffee, c.accent.base))
            .child(div().w(px(1.)).h(px(12.)).ml(t.u(2.)).bg(c.stroke_2));
        let meta = |content: String| text(Text::Meta, content, cx);
        bar(Edge::Top, cx)
            .h(px(30.))
            .flex_none()
            .flex()
            .items_center()
            .px(t.u(5.))
            .gap(t.u(5.5))
            .text_color(c.text_3)
            .child(links)
            .map(|bar| match self.live {
                Some((game, _)) => bar
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(t.u(2.))
                            .child(square(7., c.accent.base, cx))
                            .child(meta("Live".into()).text_color(c.accent.ink)),
                    )
                    .child(meta(GAMES[game].name.into()))
                    .child(meta(format!("{} / {} active", self.active(), CHEATS.len()))),
                None => bar.child(meta("Idle".into())),
            })
            .child(div().flex_1())
            .child(meta("Log".into()))
            .child(meta("Hotkeys on".into()))
            .child(meta("Impulse 0.5.0".into()).text_color(c.text_4))
    }
}
