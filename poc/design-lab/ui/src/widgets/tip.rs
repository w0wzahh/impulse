use gpui_kit::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Role as Aria, SharedString, Styled, Window, prelude::*, px,
};

use crate::{
    Text, tokens,
    widgets::{pop, text},
};

struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        pop(cx)
            .id("tip")
            .role(Aria::Tooltip)
            .aria_label(self.0.clone())
            .px(t.u(2.5))
            .py(t.u(1.5))
            .max_w(px(240.))
            .text_color(t.color.text_1)
            .child(text(Text::Tag, self.0.clone(), cx))
    }
}

/// A tooltip saying `text`, in a pop's material, for GPUI's `.tooltip(..)` on any stateful element. A hint only: the
/// control's name is its own.
pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}
