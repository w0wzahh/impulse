use std::rc::Rc;

use gpui_kit::{App, ElementId, Role as Aria, SharedString, Window, div, prelude::*, px};

use crate::{
    Text, tokens,
    widgets::{
        Size,
        control::{Press, control},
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
}

pub fn tabs(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    labels: impl IntoIterator<Item = impl Into<SharedString>>,
    current: usize,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Tabs {
    let labels = labels.into_iter().map(Into::into).collect();
    Tabs { id: id.into(), name: name.into(), labels, current, on_pick: Rc::new(on_pick) }
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, name, labels, current, on_pick } = self;
        let handles = roving::stops(id.clone(), labels.iter().cloned().map(ElementId::from), Some(current), window, cx);
        let t = tokens(cx);
        let c = t.color;
        let sizing = t.character.controls[Size::Md as usize];
        let tabs = labels.into_iter().zip(&handles).enumerate().map(|(index, (label, handle))| {
            let on_pick = on_pick.clone();
            let picked = index == current;
            let tab = styled(div(), Text::Label, t)
                .id(label.clone())
                .flex()
                .items_center()
                .h(px(sizing.height))
                .px(t.u(3.))
                .text_size(t.text(sizing.text))
                .cursor_pointer()
                // Its underline sits over the strip's hairline.
                .mb(px(-1.))
                .border_b_2()
                .border_color(if picked { c.accent.base } else { c.accent.base.opacity(0.) })
                .text_color(if picked { c.text_1 } else { c.text_2 })
                .when(!picked, |tab| tab.hover(move |style| style.text_color(c.text_1)))
                .child(label.clone());
            control(tab, Aria::Tab, label, cx)
                .track_focus(handle)
                .aria_selected(picked)
                .on_activate(move |_, window, cx| on_pick(index, window, cx))
        });
        let strip = div().id(id).flex().gap(t.u(1.)).border_b_1().border_color(c.stroke_1);
        roving::pick_keys(strip.role(Aria::TabList).aria_label(name).children(tabs), handles, on_pick)
    }
}
