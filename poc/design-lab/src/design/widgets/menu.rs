use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    Anchor, App, Bounds, Div, Pixels, Role as Aria, SharedString, Stateful, Window, anchored, base::ElementExt, div, point, prelude::*, px,
};

use super::{
    control::{Press, control},
    row::list_row,
    surface::{overlay, pop},
    text::text,
};
use crate::design::{Text, tokens};

/// What a dropdown asks its owner, who keeps whether it is open.
#[derive(Clone, Copy, Debug)]
pub enum MenuEvent {
    Open(bool),
    /// The owner sets the option and closes the menu.
    Pick(usize),
}

type OnEvent = Rc<dyn Fn(MenuEvent, &mut Window, &mut App)>;

/// A select named `name` on the face `trigger` makes of the current option's label; it opens `options` under its right
/// edge while `open`: a press on it toggles, a press outside it and the list closes, and so does scrolling it out of
/// sight.
#[derive(IntoElement)]
pub struct Dropdown {
    trigger: Stateful<Div>,
    name: SharedString,
    options: Vec<SharedString>,
    current: usize,
    open: bool,
    disabled: bool,
    width: Pixels,
    on_event: OnEvent,
}

impl Dropdown {
    pub fn new(
        trigger: impl FnOnce(SharedString) -> Stateful<Div>,
        name: impl Into<SharedString>,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        current: usize,
        on_event: impl Fn(MenuEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let options: Vec<SharedString> = options.into_iter().map(Into::into).collect();
        let trigger = trigger(options.get(current).cloned().unwrap_or_default());
        Self { trigger, name: name.into(), options, current, open: false, disabled: false, width: px(0.), on_event: Rc::new(on_event) }
    }

    /// Shows the list; its owner keeps whether it is shown.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The list's least width.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    /// Shows its value but takes no input; no tab stop.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Dropdown {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { trigger, name, options, current, open, disabled, width, on_event } = self;
        let value = options.get(current).cloned().unwrap_or_default();
        let trigger = control(trigger, Aria::ComboBox, name, cx).aria_value(value);
        if disabled {
            return trigger;
        }
        let toggle = on_event.clone();
        let trigger = trigger.relative().aria_expanded(open).on_press(move |_, window, cx| toggle(MenuEvent::Open(!open), window, cx));
        if !open {
            return trigger;
        }
        let (outside, hidden) = (on_event.clone(), on_event.clone());
        // The list's bounds of the last frame: a press on an option is not outside, so its click can land.
        let over = Rc::new(Cell::new(Bounds::default()));
        let inside = over.clone();
        let trigger = trigger.on_mouse_down_out(move |event, window, cx| {
            if !inside.get().contains(&event.position) {
                outside(MenuEvent::Open(false), window, cx);
            }
        });
        let t = tokens(cx);
        let under = Rc::new(Cell::new(Bounds::default()));
        let fitted = anchored()
            .attach_tracked(under.clone(), Anchor::BottomRight)
            .anchor(Anchor::TopRight)
            .offset(point(px(1.), px(4.)))
            .snap_to_window_with_margin(px(8.));
        let list = pop(cx)
            .id("menu")
            .role(Aria::ListBox)
            .occlude()
            .min_w(width)
            .max_h(px(300.))
            .overflow_y_scroll()
            .p(t.u(1.))
            .flex()
            .flex_col()
            .children(options.into_iter().enumerate().map(|(at, option)| {
                let pick = on_event.clone();
                control(list_row(("option", at), at == current, cx), Aria::ListBoxOption, option.clone(), cx)
                    .aria_selected(at == current)
                    .flex_none()
                    .h(px(30.))
                    .px(t.u(2.5))
                    .text_color(if at == current { t.color.accent.ink } else { t.color.text_2 })
                    .on_activate(move |_, window, cx| pick(MenuEvent::Pick(at), window, cx))
                    .child(text(Text::Tag, option, cx).truncate())
            }));
        let prepaint = move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
            under.set(bounds);
            // A list left over a trigger scrolled away would still take clicks.
            if !window.content_mask().bounds.intersects(&bounds) {
                let hidden = hidden.clone();
                window.defer(cx, move |window, cx| hidden(MenuEvent::Open(false), window, cx));
            }
        };
        // Around the list, not in it: a child of the list scrolls with its options.
        let list = div().child(list).on_prepaint(move |bounds, _, _| over.set(bounds));
        trigger.on_prepaint(prepaint).child(overlay(fitted.child(list)))
    }
}
