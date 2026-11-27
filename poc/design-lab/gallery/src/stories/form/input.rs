use gpui_kit::{AnyView, App, AppContext, Context, Entity, IntoElement, Render, Window, component::input::InputState, prelude::*};

use crate::stories::{page, section, text_box, view};

struct Fields {
    empty: Entity<InputState>,
    filled: Entity<InputState>,
}

pub fn make(window: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |cx| Fields {
        empty: cx.new(|cx| InputState::new(window, cx).placeholder("filter")),
        filled: cx.new(|cx| InputState::new(window, cx).default_value("Cyberpunk 2077")),
    })
}

impl Render for Fields {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page(cx)
            .child(section("EMPTY", cx).child(text_box(&self.empty, "Filter", false, cx)))
            .child(section("FILLED", cx).child(text_box(&self.filled, "Game", false, cx)))
            .child(section("DISABLED", cx).child(text_box(&self.filled, "Game", true, cx)))
    }
}
