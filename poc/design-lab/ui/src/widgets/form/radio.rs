use std::rc::Rc;

use gpui_kit::{App, ElementId, Role as Aria, SharedString, Toggled, Window, div, prelude::*, px};

use crate::{
    Radius, Text, tokens,
    widgets::{
        control::{Press, control},
        roving::{self, OnPick},
        text::styled,
    },
};

const SIDE: f32 = 16.;
const DOT: f32 = 8.;

/// One of a few options as labeled circles, a radio group: one tab stop, at the current option; the arrows, Home and
/// End pick. An option's label is its identity.
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    name: SharedString,
    options: Vec<SharedString>,
    current: usize,
    horizontal: bool,
    on_pick: OnPick,
}

pub fn radio_group(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    options: impl IntoIterator<Item = impl Into<SharedString>>,
    current: usize,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> RadioGroup {
    let options = options.into_iter().map(Into::into).collect();
    RadioGroup { id: id.into(), name: name.into(), options, current, horizontal: false, on_pick: Rc::new(on_pick) }
}

impl RadioGroup {
    /// Side by side, not one under another.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, name, options, current, horizontal, on_pick } = self;
        let handles = roving::stops(id.clone(), options.iter().cloned().map(ElementId::from), Some(current), window, cx);
        let t = tokens(cx);
        let c = t.color;
        let items = options.into_iter().zip(&handles).enumerate().map(|(index, (option, handle))| {
            let on_pick = on_pick.clone();
            let picked = index == current;
            let circle = div()
                .size(px(SIDE))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(px(SIDE / 2.))
                .border_1()
                .border_color(if picked { c.accent.base } else { c.stroke_2 })
                .when(picked, |circle| circle.child(div().size(px(DOT)).rounded(px(DOT / 2.)).bg(c.accent.base)));
            let row = styled(div(), Text::Body, t)
                .id(option.clone())
                .flex()
                .items_center()
                .gap(t.u(2.5))
                .py(px(2.))
                .rounded(t.radius(Radius::Sm))
                .cursor_pointer()
                .text_color(if picked { c.text_1 } else { c.text_2 })
                .when(!picked, |row| row.hover(move |style| style.text_color(c.text_1)))
                .child(circle)
                .child(option.clone());
            control(row, Aria::RadioButton, option, cx)
                .track_focus(handle)
                .aria_toggled(if picked { Toggled::True } else { Toggled::False })
                .on_activate(move |_, window, cx| on_pick(index, window, cx))
        });
        let group = div().id(id).flex().map(|group| if horizontal { group.gap(t.u(5.)) } else { group.flex_col().gap(t.u(2.)) });
        roving::pick_keys(group.role(Aria::RadioGroup).aria_label(name).children(items), handles, on_pick)
    }
}
