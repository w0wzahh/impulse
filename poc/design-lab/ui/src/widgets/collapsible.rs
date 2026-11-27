use std::rc::Rc;

use gpui_kit::{AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, Role as Aria, SharedString, Window, div, prelude::*};
use gpui_kit::{StyleRefinement, base::StyledExt};

use crate::{
    tokens,
    widgets::{
        button::glyph,
        control::{Press, control},
        icon,
    },
};

const GLYPH: f32 = 14.;

pub(crate) type OnToggle = Rc<dyn Fn(bool, &mut Window, &mut App)>;

struct Fold {
    id: ElementId,
    name: SharedString,
    open: bool,
    on_toggle: OnToggle,
}

/// A header over a body. With `fold` the whole header is a button with a chevron at its end that opens and closes the
/// body; without it the body is always there. The caller keeps whether it is open, as a select's owner does.
#[derive(IntoElement)]
pub struct Collapsible {
    header: AnyElement,
    fold: Option<Fold>,
    glyphs: (&'static str, &'static str),
    body: Vec<AnyElement>,
    style: StyleRefinement,
}

pub fn collapsible(header: impl IntoElement) -> Collapsible {
    Collapsible {
        header: header.into_any_element(),
        fold: None,
        glyphs: (glyph::CHEVRON_DOWN, glyph::CHEVRON_UP),
        body: Vec::new(),
        style: StyleRefinement::default(),
    }
}

impl Collapsible {
    /// Makes the header a button named `name`, which sends the state it asks for.
    pub fn fold(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        open: bool,
        on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.fold_with(id, name, open, Rc::new(on_toggle))
    }

    /// `fold` for a callback already boxed.
    pub(crate) fn fold_with(mut self, id: impl Into<ElementId>, name: impl Into<SharedString>, open: bool, on_toggle: OnToggle) -> Self {
        self.fold = Some(Fold { id: id.into(), name: name.into(), open, on_toggle });
        self
    }

    /// The svgs of the chevron closed and open, paths in the app's assets, over the stock down and up.
    pub fn glyphs(mut self, closed: &'static str, open: &'static str) -> Self {
        self.glyphs = (closed, open);
        self
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl Styled for Collapsible {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Collapsible {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { header, fold, glyphs, body, style } = self;
        let t = tokens(cx);
        let open = fold.as_ref().is_none_or(|fold| fold.open);
        let head = match fold {
            None => div().child(header).into_any_element(),
            Some(Fold { id, name, open, on_toggle }) => {
                let chevron = icon(if open { glyphs.1 } else { glyphs.0 }, GLYPH, t.color.text_3);
                let row = div()
                    .id(id)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(t.u(2.))
                    .w_full()
                    .cursor_pointer()
                    .child(div().min_w_0().flex_1().child(header))
                    .child(chevron);
                control(row, Aria::Button, name, cx)
                    .aria_expanded(open)
                    .on_press(move |_, window, cx| on_toggle(!open, window, cx))
                    .into_any_element()
            }
        };
        div().flex().flex_col().gap(t.u(2.)).child(head).when(open, |column| column.children(body)).refine_style(&style)
    }
}
