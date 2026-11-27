use gpui_kit::{AnyElement, App, Div, ElementId, Role as Aria, SharedString, Stateful, Window, div, prelude::*};

use crate::{
    Radius, tokens,
    widgets::{
        anchor::{Anchor, anchor_if},
        control::control,
        roving,
    },
};

/// Rows to pick from in `list`, the caller's box: one tab stop, at the row focused, else the current, else the first;
/// the arrows, Home and End move the focus, Enter and Space activate. A row is `control(.., ListBoxOption, ..)` with
/// `on_activate` and an id of its own, not its position; a `child` between rows, a heading, takes no focus.
#[derive(IntoElement)]
pub struct ListBox {
    list: Stateful<Div>,
    name: SharedString,
    current: Option<usize>,
    entries: Vec<Entry>,
    /// In a pop: whether the current row takes the focus.
    pop: Option<bool>,
    anchor: Option<Anchor>,
}

#[expect(clippy::large_enum_variant, reason = "mostly rows: a box would allocate each for nothing")]
enum Entry {
    Row(Stateful<Div>),
    Other(AnyElement),
}

impl ListBox {
    pub fn new(list: Stateful<Div>, name: impl Into<SharedString>, current: Option<usize>) -> Self {
        Self { list, name: name.into(), current, entries: Vec::new(), pop: None, anchor: None }
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = Stateful<Div>>) -> Self {
        self.entries.extend(rows.into_iter().map(Entry::Row));
        self
    }

    /// A pop's list, reached by opening it: no row is a tab stop. `focus` gives the current row the focus once this
    /// frame is drawn.
    pub fn in_pop(mut self, focus: bool) -> Self {
        self.pop = Some(focus);
        self
    }

    /// Each row a tour's target as `anchor.item(at)`, `at` its place among the rows.
    pub fn anchor(mut self, anchor: Option<Anchor>) -> Self {
        self.anchor = anchor;
        self
    }
}

impl ParentElement for ListBox {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.entries.extend(elements.into_iter().map(Entry::Other));
    }
}

impl RenderOnce for ListBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { mut list, name, current, mut entries, pop, anchor } = self;
        let rows = entries.iter_mut().filter_map(|entry| match entry {
            Entry::Row(row) => Some(id_of(row)),
            Entry::Other(_) => None,
        });
        let rest = pop.is_none().then(|| current.unwrap_or(0));
        let handles = roving::stops(id_of(&mut list), rows.collect::<Vec<_>>(), rest, window, cx);
        if let Some(handle) = current.filter(|_| pop == Some(true)).and_then(|at| handles.get(at)).cloned() {
            window.defer(cx, move |window, cx| handle.focus(window, cx));
        }
        let mut stops = handles.iter().enumerate();
        let children = entries.into_iter().map(|entry| match entry {
            Entry::Row(row) => {
                let (at, handle) = stops.next().expect("a stop per row");
                anchor_if(anchor.map(|anchor| anchor.item(at)), row.track_focus(handle).aria_selected(Some(at) == current))
            }
            Entry::Other(other) => other,
        });
        list.role(Aria::ListBox).aria_label(name).children(children).on_key_down(move |event, window, cx| {
            if let Some(to) = roving::moved(&handles, &event.keystroke.key, window) {
                handles[to].focus(window, cx);
                cx.stop_propagation();
            }
        })
    }
}

pub(super) fn id_of(element: &mut Stateful<Div>) -> ElementId {
    element.interactivity().element_id.clone().expect("a stateful element has an id")
}

/// A row's look: washed while `selected`, else lit on hover. Its collection gives it a role (`control`) and decides
/// whether it is a tab stop.
pub fn list_row(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let c = t.color;
    // A filled pick marks the row itself and takes a grey wash; a soft one takes the accent's.
    let wash = if t.character.solid_pick { c.selected } else { c.accent.soft };
    div().id(id).flex().items_center().rounded(t.radius(Radius::Base)).cursor_pointer().map(|row| match selected {
        true => row.bg(wash),
        false => row.hover(move |style| style.bg(c.hover)),
    })
}

/// A `list_row` that is a `ListBox`'s option named `name`: its role and its ring. The caller adds `on_activate`.
pub fn list_option(id: impl Into<ElementId>, name: impl Into<SharedString>, selected: bool, cx: &App) -> Stateful<Div> {
    control(list_row(id, selected, cx), Aria::ListBoxOption, name, cx)
}
