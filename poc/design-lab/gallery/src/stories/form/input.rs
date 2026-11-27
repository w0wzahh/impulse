use gpui_kit::{AnyView, App, AppContext, Context, Entity, IntoElement, Render, Window, component::input::InputState, div, prelude::*, px};
use tweak_ui::{
    Text, tokens,
    widgets::{frame, input},
};

use crate::stories::{page, section, view};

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
        let t = tokens(cx);
        let field = |state: &Entity<InputState>, disabled: bool| {
            frame(cx)
                .w(px(280.))
                .h(px(32.))
                .px(t.u(3.))
                .flex()
                .items_center()
                .child(div().flex_1().child(input(state, Text::Field, cx).disabled(disabled)))
        };
        page(cx)
            .child(section("EMPTY", cx).child(field(&self.empty, false)))
            .child(section("FILLED", cx).child(field(&self.filled, false)))
            .child(section("DISABLED", cx).child(field(&self.filled, true)))
    }
}
