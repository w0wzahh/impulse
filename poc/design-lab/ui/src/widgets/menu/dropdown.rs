use std::{cell::Cell, mem, rc::Rc};

use gpui_kit::{
    Anchor as Corner, App, Bounds, Div, Entity, FocusHandle, Pixels, Role as Aria, SharedString, Stateful, Window, anchored,
    base::ElementExt, div, point, prelude::*, px,
};

use crate::widgets::{
    anchor::{Anchor, anchor_if, pressing},
    control::{Dismiss, FocusNext, FocusPrev, Press, control},
    menu::list::{ListBox, id_of, list_option},
    surface::{overlay, pop},
    text::text,
};
use crate::{Text, tokens};

/// What a dropdown asks its owner, who keeps whether it is open.
#[derive(Clone, Copy, Debug)]
pub enum MenuEvent {
    Open(bool),
    /// The owner sets the option and closes the menu.
    Pick(usize),
}

type OnEvent = Rc<dyn Fn(MenuEvent, &mut Window, &mut App)>;

/// A select named `name` on the face `trigger` makes of the current option's label; it opens `options` under it, as wide
/// as the trigger, while `open`: a press on it or Down and Up open it, a press outside it and the list closes, and so does
/// scrolling it out of sight. The open list has the focus: Escape closes it, Tab closes it and moves on; a pick or
/// Escape gives the focus back to the trigger.
#[derive(IntoElement)]
pub struct Dropdown {
    trigger: Stateful<Div>,
    name: SharedString,
    options: Vec<SharedString>,
    current: usize,
    open: bool,
    disabled: bool,
    width: Option<Pixels>,
    anchor: Option<Anchor>,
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
        let on_event = Rc::new(on_event);
        Self { trigger, name: name.into(), options, current, open: false, disabled: false, width: None, anchor: None, on_event }
    }

    /// Shows the list; its owner keeps whether it is shown.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The list's least width, in place of the trigger's.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// Shows its value but takes no input; no tab stop.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A tour's target: the trigger as `anchor`, an option as `anchor.item(at)`.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = Some(anchor);
        self
    }
}

/// Kept under the trigger's id: its focus, whether the list was open last frame, and the trigger's width then.
struct Held {
    trigger: FocusHandle,
    open: bool,
    width: Pixels,
}

impl RenderOnce for Dropdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        anchor_if(self.anchor, self.face(window, cx))
    }
}

impl Dropdown {
    fn face(self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let Self { trigger, name, options, current, open, disabled, width, anchor, on_event } = self;
        let value = options.get(current).cloned().unwrap_or_default();
        let mut trigger = control(trigger, Aria::ComboBox, name.clone(), cx).aria_value(value);
        if disabled {
            return trigger;
        }
        let held = window.use_keyed_state(id_of(&mut trigger), cx, |_, cx| Held {
            trigger: cx.focus_handle().tab_stop(true),
            open: false,
            width: px(0.),
        });
        let (focus, was_open) = held.update(cx, |held, _| (held.trigger.clone(), mem::replace(&mut held.open, open)));
        let trigger_width = held.read(cx).width;
        let remember = held.clone();
        let toggle = on_event.clone();
        // Its tab stop is its handle's.
        let trigger = trigger
            .relative()
            .aria_expanded(open)
            .track_focus(&focus)
            .on_activate(move |_, window, cx| toggle(MenuEvent::Open(!open), window, cx));
        if !open {
            let opens = on_event.clone();
            return trigger.on_prepaint(move |bounds, window, cx| remember_width(&remember, bounds, window, cx)).on_key_down(
                move |event, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "down" | "up") {
                        pressing(window, cx, |window, cx| opens(MenuEvent::Open(true), window, cx));
                        cx.stop_propagation();
                    }
                },
            );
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
            .attach_tracked(under.clone(), Corner::BottomLeft)
            .anchor(Corner::TopLeft)
            .offset(point(px(0.), px(4.)))
            .snap_to_window_with_margin(px(8.));
        let rows = options.into_iter().enumerate().map(|(at, option)| {
            let (pick, focus) = (on_event.clone(), focus.clone());
            list_option(("option", at), option.clone(), at == current, cx)
                .flex_none()
                .h(px(30.))
                .px(t.u(2.5))
                .text_color(if at == current { t.color.accent.ink } else { t.color.text_2 })
                .on_activate(move |_, window, cx| {
                    focus.focus(window, cx);
                    pick(MenuEvent::Pick(at), window, cx);
                })
                .child(text(Text::Tag, option, cx).truncate())
        });
        let list = pop(cx)
            .id("menu")
            .occlude()
            .min_w(width.unwrap_or(trigger_width))
            .max_h(px(300.))
            .overflow_y_scroll()
            .p(t.u(1.))
            .flex()
            .flex_col();
        let list = ListBox::new(list, name, Some(current)).rows(rows).in_pop(!was_open).anchor(anchor);
        // The focus back on the trigger, then `then` from there.
        let close = |then: fn(&mut Window, &mut App)| {
            let (focus, close) = (focus.clone(), on_event.clone());
            move |window: &mut Window, cx: &mut App| {
                focus.focus(window, cx);
                close(MenuEvent::Open(false), window, cx);
                then(window, cx);
            }
        };
        let (dismiss, next, prev) =
            (close(|_, _| {}), close(|window, cx| window.focus_next(cx)), close(|window, cx| window.focus_prev(cx)));
        let prepaint = move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
            under.set(bounds);
            remember_width(&remember, bounds, window, cx);
            // A list left over a trigger scrolled away would still take clicks.
            if !window.content_mask().bounds.intersects(&bounds) {
                let hidden = hidden.clone();
                window.defer(cx, move |window, cx| hidden(MenuEvent::Open(false), window, cx));
            }
        };
        // Around the list, not in it: a child of the list scrolls with its options.
        let list = div().child(list).on_prepaint(move |bounds, _, _| over.set(bounds));
        // On the trigger, not the list: a right press focuses the trigger and leaves the list open.
        trigger
            .on_action(move |_: &Dismiss, window, cx| dismiss(window, cx))
            .on_action(move |_: &FocusNext, window, cx| next(window, cx))
            .on_action(move |_: &FocusPrev, window, cx| prev(window, cx))
            .on_prepaint(prepaint)
            .child(overlay(fitted.child(list)))
    }
}

/// The trigger's width for the list; a change repaints the view once this frame is drawn, which a notify in prepaint
/// would not do.
fn remember_width(held: &Entity<Held>, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let changed = held.update(cx, |held, _| mem::replace(&mut held.width, bounds.size.width) != bounds.size.width);
    if changed {
        let held = held.clone();
        window.defer(cx, move |_, cx| held.update(cx, |_, cx| cx.notify()));
    }
}
