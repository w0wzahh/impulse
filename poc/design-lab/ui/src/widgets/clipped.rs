//! Text on one line that is cut with an ellipsis where its box is too narrow, and says all of it in a tip, only then.

use gpui_kit::{
    App, ElementId, FontWeight, IntoElement, SharedString, StyleRefinement, Styled, StyledText, Window, base::StyledExt, div, prelude::*,
    px,
};

use crate::{
    Radius, Text, tokens,
    widgets::{
        text::styled,
        tip::{WithTip, tip},
    },
};

/// `content` in `role`, cut where its box is too narrow (`min_w_0`, a width or a flex item that shrinks): the whole of it
/// is the tip of the part that shows, while it is cut, and there is none while it fits. `id` is its own among its
/// siblings, as the tip's key.
#[derive(IntoElement)]
pub struct Clipped {
    id: ElementId,
    role: Text,
    content: SharedString,
    style: StyleRefinement,
}

pub fn clipped(id: impl Into<ElementId>, role: Text, content: impl Into<SharedString>) -> Clipped {
    Clipped { id: id.into(), role, content: content.into(), style: StyleRefinement::default() }
}

impl Styled for Clipped {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Clipped {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, role, content, style } = self;
        let text = StyledText::new(content.clone());
        let layout = text.layout().clone();
        styled(div(), role, tokens(cx)).id(id).truncate().refine_style(&style).child(text).tip(tip(content).if_cut(layout))
    }
}

/// A key or a chord: shrinks with its row, its text cut.
pub fn keycap(id: impl Into<ElementId>, text: impl Into<SharedString>, cx: &App) -> Clipped {
    let t = tokens(cx);
    clipped(id, Text::Tag, text)
        .min_w_0()
        .px(px(6.))
        .py(px(3.))
        .font_weight(FontWeight::MEDIUM)
        .rounded(t.radius(Radius::Sm))
        .border_1()
        .border_color(t.color.stroke_2)
        .bg(t.color.hover)
        .text_color(t.color.text_2)
}
