use std::rc::Rc;

use gpui_kit::{App, ElementId, Role as Aria, SharedString, Window, div, prelude::*, px};
use gpui_kit::{StyleRefinement, base::StyledExt};

use crate::{
    Text, tokens,
    widgets::{
        Size,
        control::control,
        roving::{self, OnPick},
        text::styled,
    },
};

/// The strip of a tab set, one tab shown at a time: one tab stop, at the current tab; the arrows, Home and End pick.
/// A tab's label is its identity. The panel is the caller's, drawn by the current index.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    name: SharedString,
    labels: Vec<SharedString>,
    current: usize,
    on_pick: OnPick,
    style: StyleRefinement,
}

pub fn tabs(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    labels: impl IntoIterator<Item = impl Into<SharedString>>,
    current: usize,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Tabs {
    let labels = labels.into_iter().map(Into::into).collect();
    Tabs { id: id.into(), name: name.into(), labels, current, on_pick: Rc::new(on_pick), style: StyleRefinement::default() }
}

impl Styled for Tabs {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, name, labels, current, on_pick, style } = self;
        let handles = roving::stops(id.clone(), labels.iter().cloned().map(ElementId::from), Some(current), window, cx);
        let t = tokens(cx);
        let c = t.color;
        let sizing = t.character.controls[Size::Md as usize];
        let tabs = labels.into_iter().zip(&handles).enumerate().map(|(index, (label, handle))| {
            let picked = index == current;
            let tab = styled(div(), Text::Label, t)
                .id(label.clone())
                .flex()
                .items_center()
                .h(px(sizing.height))
                .px(t.u(3.))
                .text_size(t.text(sizing.text))
                .cursor_pointer()
                .border_b_2()
                .border_color(if picked { c.accent.base } else { c.accent.base.opacity(0.) })
                .text_color(if picked { c.text_1 } else { c.text_2 })
                .when(!picked, |tab| tab.hover(move |style| style.text_color(c.text_1)))
                .child(label.clone());
            roving::pick_item(control(tab, Aria::Tab, label, cx).aria_selected(picked), handle, index, &on_pick)
        });
        // The hairline is the first child, so the picked tab's underline paints over it: a border would paint after them.
        let hairline = div().absolute().left_0().right_0().bottom_0().h(px(1.)).bg(c.stroke_1);
        let strip = div().id(id).relative().flex().gap(t.u(1.)).child(hairline);
        roving::pick_keys(strip.refine_style(&style).role(Aria::TabList).aria_label(name).children(tabs), handles, on_pick)
    }
}
