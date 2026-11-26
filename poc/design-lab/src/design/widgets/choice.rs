use std::rc::Rc;

use gpui_kit::{App, Div, ElementId, FocusHandle, Hsla, Role as Aria, SharedString, Stateful, Toggled, Window, div, prelude::*, px};

use super::{
    control::{Press, control},
    text::styled,
};
use crate::design::{Radius, Text, Tokens, tokens};

type OnPick = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// One of a few options, a radio group: one tab stop, at the current option; the arrows pick its neighbors.
/// Soft: the current one in the accent's wash, in a well (the web's `ToggleGroup`). Solid: filled with the accent, in
/// a hairline frame (Impulse's).
#[derive(IntoElement)]
pub struct Segmented {
    id: ElementId,
    name: SharedString,
    options: Vec<SharedString>,
    current: usize,
    on_pick: OnPick,
}

pub fn segmented(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    options: impl IntoIterator<Item = impl Into<SharedString>>,
    current: usize,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Segmented {
    let options = options.into_iter().map(Into::into).collect();
    Segmented { id: id.into(), name: name.into(), options, current, on_pick: Rc::new(on_pick) }
}

impl RenderOnce for Segmented {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, name, options, current, on_pick } = self;
        // Kept by id: an arrow focuses its neighbor's handle, never the window's next tab stop.
        let held = window.use_keyed_state(id.clone(), cx, |_, _| Vec::<FocusHandle>::new());
        let handles = held.update(cx, |handles, cx| {
            handles.resize_with(options.len(), || cx.focus_handle());
            handles.iter().enumerate().map(|(at, handle)| handle.clone().tab_stop(at == current)).collect::<Vec<_>>()
        });
        let t = tokens(cx);
        let c = t.color;
        let solid = t.character.solid_pick;
        let track = div().id(id).flex().h(px(t.character.compact)).rounded(t.radius(Radius::Base)).map(|track| match solid {
            true => track.border_1().border_color(c.stroke_2),
            // The hover wash reads on every surface.
            false => track.p(px(3.)).gap(px(2.)).bg(c.hover),
        });
        let cells = options.into_iter().zip(&handles).enumerate().map(|(index, (option, handle))| {
            let on_pick = on_pick.clone();
            let lit = (index == current).then_some(if solid { (c.accent.base, c.accent.fg) } else { (c.accent.soft, c.accent.ink) });
            control(cell(option.clone(), lit, t).id(index), Aria::RadioButton, option, cx)
                .track_focus(handle)
                .aria_toggled(if index == current { Toggled::True } else { Toggled::False })
                .flex_1()
                .h_full()
                .cursor_pointer()
                .when(lit.is_none(), |cell| cell.hover(move |style| style.text_color(c.text_1)))
                .on_activate(move |_, window, cx| on_pick(index, window, cx))
        });
        track.role(Aria::RadioGroup).aria_label(name).children(cells).on_key_down(move |event, window, cx| {
            let by = match event.keystroke.key.as_str() {
                "left" | "up" => -1,
                "right" | "down" => 1,
                _ => return,
            };
            let Some(at) = handles.iter().position(|handle| handle.is_focused(window)) else { return };
            let Some(next) = at.checked_add_signed(by).filter(|&next| next < handles.len()) else { return };
            handles[next].focus(window, cx);
            on_pick(next, window, cx);
            cx.stop_propagation();
        })
    }
}

/// A switch named `name`; the caller adds `on_press`.
pub fn switch(id: impl Into<ElementId>, name: impl Into<SharedString>, on: bool, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let c = t.color;
    let face = div().id(id).flex().flex_none().cursor_pointer().aria_toggled(if on { Toggled::True } else { Toggled::False });
    let face = match t.character.solid_pick {
        // An off-on pair, as Impulse's.
        true => {
            let pair = |text, lit| cell(text, lit, t).w(px(34.)).h_full().px_0();
            face.h(px(t.character.compact))
                .border_1()
                .border_color(c.stroke_2)
                .rounded(t.radius(Radius::Sm))
                .child(pair("Off", (!on).then_some((c.neutral.soft, c.text_1))))
                .child(pair("On", on.then_some((c.accent.base, c.accent.fg))))
        }
        false => face
            .items_center()
            .w(px(34.))
            .h(px(20.))
            .p(px(2.))
            .rounded(px(10.))
            .bg(if on { c.accent.base } else { c.stroke_3 })
            .when(on, |track| track.justify_end())
            .child(div().size(px(16.)).rounded(px(8.)).bg(c.thumb).shadow(vec![t.thumb_shadow.clone()])),
    };
    control(face, Aria::Switch, name, cx)
}

/// A color to pick, named `name`, ringed while picked; the caller adds `on_press`.
pub fn swatch(id: impl Into<ElementId>, name: impl Into<SharedString>, color: impl Into<Hsla>, picked: bool, cx: &App) -> Stateful<Div> {
    let ring = tokens(cx).color.text_1;
    let face = div()
        .id(id)
        .size(px(26.))
        .flex_none()
        .p(px(3.))
        .rounded(px(13.))
        .border_2()
        .border_color(if picked { ring } else { ring.opacity(0.) })
        .cursor_pointer()
        .aria_toggled(if picked { Toggled::True } else { Toggled::False })
        .child(div().size_full().rounded(px(9.)).bg(color.into()));
    control(face, Aria::RadioButton, name, cx)
}

/// An option's box: `lit` is its fill and ink, else it is muted.
fn cell(text: impl Into<SharedString>, lit: Option<(Hsla, Hsla)>, t: &Tokens) -> Div {
    styled(div(), Text::Tag, t)
        .flex()
        .justify_center()
        .items_center()
        .px(t.u(3.))
        .rounded(t.radius(Radius::Sm))
        .map(|cell| match lit {
            Some((fill, ink)) => cell.bg(fill).text_color(ink),
            None => cell.text_color(t.color.text_2),
        })
        .child(text.into())
}
