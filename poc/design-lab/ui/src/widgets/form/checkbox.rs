use std::rc::Rc;

use gpui_kit::{
    App, ClickEvent, ElementId, SharedString, Window,
    base::{Checkbox as Base, CheckboxState, StateStyle},
    prelude::*,
    px,
};

use crate::{
    Radius, tokens,
    widgets::{
        button::glyph,
        control::{DISABLED, Press, ring},
        icon,
    },
};

const SIDE: f32 = 16.;
const GLYPH: f32 = 12.;

type OnPress = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A checkbox's state; `Mixed` is a select-all over some of its items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Off,
    On,
    Mixed,
}

impl From<bool> for Check {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

/// A checkbox named `name`, in the kit's look over gpui-base's: its role, focus and state are the primitive's. Without
/// `on_press` it is a look-only sample: no tab stop.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    name: SharedString,
    check: Check,
    glyphs: (&'static str, &'static str),
    disabled: bool,
    on_press: Option<OnPress>,
}

pub fn checkbox(id: impl Into<ElementId>, name: impl Into<SharedString>, check: impl Into<Check>) -> Checkbox {
    Checkbox {
        id: id.into(),
        name: name.into(),
        check: check.into(),
        glyphs: (glyph::CHECK, glyph::MINUS),
        disabled: false,
        on_press: None,
    }
}

impl Checkbox {
    /// The svgs of `On` and `Mixed`, paths in the app's assets, over the stock check and minus.
    pub fn glyphs(mut self, on: &'static str, mixed: &'static str) -> Self {
        self.glyphs = (on, mixed);
        self
    }

    /// Takes no press and no focus, and is read as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, name, check, glyphs, disabled, on_press } = self;
        let t = tokens(cx);
        let c = t.color;
        let (state, mark) = match check {
            Check::Off => (CheckboxState::Unchecked, None),
            Check::On => (CheckboxState::Checked, Some(glyphs.0)),
            Check::Mixed => (CheckboxState::Indeterminate, Some(glyphs.1)),
        };
        let filled = move |style: StateStyle| style.bg(c.accent.base).border_color(c.accent.base);
        let face = Base::new(id)
            .state(state)
            .disabled(disabled)
            .accessibility_label(name)
            .tab_stop(on_press.is_some())
            .size(px(SIDE))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(t.radius(Radius::Sm))
            .border_1()
            .border_color(c.stroke_2)
            .cursor_pointer()
            .styles(|styles| styles.checked(filled).indeterminate(filled).disabled(|style| style.opacity(DISABLED)))
            .when(check == Check::Off && !disabled, |face| face.hover(move |style| style.bg(c.hover)))
            .when_some(mark, |face, path| face.child(icon(path, GLYPH, c.accent.fg)));
        let face = ring(face, false, cx);
        match on_press.filter(|_| !disabled) {
            Some(handler) => face.on_press(move |event, window, cx| handler(event, window, cx)),
            None => face,
        }
    }
}
