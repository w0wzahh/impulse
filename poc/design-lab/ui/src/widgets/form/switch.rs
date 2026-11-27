use std::rc::Rc;

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement, Interactivity, SharedString, StatefulInteractiveElement, StyleRefinement, Styled,
    Window, base::Switch as Base, div, prelude::*, px,
};

use super::choice::cell;
use crate::{
    Radius, tokens,
    widgets::control::{DISABLED, OnPress, press_if, ring},
};

/// A switch named `name`, in the kit's look over gpui-base's: its role, focus and state are the primitive's. It is an
/// element as any other: styled (`.w(..)`, `.ml_auto()`), given a `.tip(..)`, an `on_hover`. `disabled` gates `on_press`,
/// not a raw `on_click`. Without `on_press` it is a look-only sample: no tab stop.
#[derive(IntoElement)]
pub struct Switch {
    face: Base,
    disabled: bool,
    on_press: Option<OnPress>,
}

pub fn switch(id: impl Into<ElementId>, name: impl Into<SharedString>, on: bool, cx: &App) -> Switch {
    let t = tokens(cx);
    let c = t.color;
    let base = Base::new(id)
        .checked(on)
        .accessibility_label(name)
        .tab_stop(false)
        .flex()
        .flex_none()
        .cursor_pointer()
        .styles(|styles| styles.disabled(|style| style.opacity(DISABLED)));
    let face = match t.character.solid_pick {
        // An off-on pair, as Impulse's.
        true => {
            let pair = |text, lit| cell(text, lit, t).w(px(34.)).h_full().px_0();
            base.h(px(t.character.compact))
                .border_1()
                .border_color(c.stroke_2)
                .rounded(t.radius(Radius::Sm))
                .child(pair("Off", (!on).then_some((c.neutral.soft, c.text_1))))
                .child(pair("On", on.then_some((c.accent.base, c.accent.fg))))
        }
        false => base
            .items_center()
            .w(px(34.))
            .h(px(20.))
            .p(px(2.))
            .rounded(px(10.))
            .bg(c.stroke_3)
            .styles(|styles| styles.checked(|style| style.bg(c.accent.base).justify_end()))
            .child(div().size(px(16.)).rounded(px(8.)).bg(c.thumb).shadow(vec![t.thumb_shadow.clone()])),
    };
    Switch { face: ring(face, false, cx), disabled: false, on_press: None }
}

impl Switch {
    /// Takes no press and no focus, and is read as disabled. As gpui-base's, a left press on it stops there: a pressable
    /// row under it does not get it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

impl Styled for Switch {
    fn style(&mut self) -> &mut StyleRefinement {
        self.face.style()
    }
}

impl InteractiveElement for Switch {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.face.interactivity()
    }
}

impl StatefulInteractiveElement for Switch {}

impl RenderOnce for Switch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { face, disabled, on_press } = self;
        let face = face.disabled(disabled).tab_stop(on_press.is_some());
        press_if(face, on_press, disabled)
    }
}
