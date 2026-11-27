use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, div, prelude::*, px};
use tweak_ui::{
    Text, tokens,
    widgets::{hint, text},
};

use super::{page, section, view};

const ROLES: [Text; 12] = [
    Text::Eyebrow,
    Text::Meta,
    Text::Tag,
    Text::Field,
    Text::Hint,
    Text::Body,
    Text::Name,
    Text::Label,
    Text::Heading,
    Text::Title,
    Text::Display,
    Text::Figure,
];

struct Roles;

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Roles)
}

impl Render for Roles {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        page(cx).child(section("ROLES", cx).children(ROLES.iter().map(|&role| {
            div()
                .flex()
                .items_baseline()
                .gap(t.u(4.))
                .child(div().w(px(90.)).flex_none().child(hint(format!("{role:?}"), cx)))
                .child(text(role, "The quick brown fox 1,234", cx).text_color(t.color.text_1))
        })))
    }
}
