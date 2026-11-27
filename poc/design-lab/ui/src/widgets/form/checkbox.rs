use std::rc::Rc;

use gpui_kit::{App, ClickEvent, ElementId, Role as Aria, SharedString, Toggled, Window, div, prelude::*, px};

use crate::{
    Radius, tokens,
    widgets::{
        button::glyph,
        control::{Press, control},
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

/// A checkbox named `name`. Without `on_press` it is a look-only sample: no tab stop.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    name: SharedString,
    check: Check,
    glyphs: (&'static str, &'static str),
    on_press: Option<OnPress>,
}

pub fn checkbox(id: impl Into<ElementId>, name: impl Into<SharedString>, check: impl Into<Check>) -> Checkbox {
    Checkbox { id: id.into(), name: name.into(), check: check.into(), glyphs: (glyph::CHECK, glyph::MINUS), on_press: None }
}

impl Checkbox {
    /// The svgs of `On` and `Mixed`, paths in the app's assets, over the stock check and minus.
    pub fn glyphs(mut self, on: &'static str, mixed: &'static str) -> Self {
        self.glyphs = (on, mixed);
        self
    }

    pub fn on_press(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, name, check, glyphs, on_press } = self;
        let t = tokens(cx);
        let c = t.color;
        let (mark, toggled) = match check {
            Check::Off => (None, Toggled::False),
            Check::On => (Some(glyphs.0), Toggled::True),
            Check::Mixed => (Some(glyphs.1), Toggled::Mixed),
        };
        let face = div()
            .id(id)
            .size(px(SIDE))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(t.radius(Radius::Sm))
            .border_1()
            .cursor_pointer()
            .aria_toggled(toggled)
            .map(|face| match mark {
                Some(path) => face.bg(c.accent.base).border_color(c.accent.base).child(icon(path, GLYPH, c.accent.fg)),
                None => face.border_color(c.stroke_2).hover(move |style| style.bg(c.hover)),
            });
        control(face, Aria::CheckBox, name, cx)
            .when_some(on_press, |face, handler| face.on_press(move |event, window, cx| handler(event, window, cx)))
    }
}
