use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, StyleRefinement, Styled, Window, base::StyledExt, div,
    prelude::*, px,
};

use crate::{
    Text, tokens,
    widgets::{name, pop, text},
};

/// The width a card is its own up to; a narrower window narrows it.
const WIDTH: f32 = 420.;

/// What a dialog is made of: a `pop` with a title, a description, a body (its children) and actions at the end.
#[derive(IntoElement)]
pub struct DialogCard {
    title: Option<SharedString>,
    description: Option<SharedString>,
    body: Vec<AnyElement>,
    actions: Vec<AnyElement>,
    style: StyleRefinement,
}

pub fn dialog_card() -> DialogCard {
    DialogCard { title: None, description: None, body: Vec::new(), actions: Vec::new(), style: StyleRefinement::default() }
}

impl DialogCard {
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The buttons at the card's end, in order; the last is the one that goes on.
    pub fn actions(mut self, actions: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.actions.extend(actions.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl ParentElement for DialogCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl Styled for DialogCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for DialogCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = tokens(cx);
        let Self { title, description, body, actions, style } = self;
        pop(cx)
            .w(px(WIDTH))
            .min_w_0()
            .max_w_full()
            .p(t.u(5.))
            .flex()
            .flex_col()
            .gap(t.u(3.))
            .children(title.map(|title| name(title, cx)))
            .children(description.map(|text_| text(Text::Body, text_, cx).text_color(t.color.text_2)))
            .children(body)
            .when(!actions.is_empty(), |card| card.child(div().flex().justify_end().gap(t.u(2.)).pt(t.u(2.)).children(actions)))
            .refine_style(&style)
    }
}
