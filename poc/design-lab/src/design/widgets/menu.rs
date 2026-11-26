use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    Anchor, App, Bounds, Div, MouseButton, Pixels, SharedString, Stateful, Window, anchored, base::ElementExt, deferred, point, prelude::*,
    px,
};

use super::{row::list_row, surface::pop, text::text};
use crate::design::{Text, tokens};

/// What a dropdown asks its owner, who keeps whether it is open.
#[derive(Clone, Copy, Debug)]
pub enum MenuEvent {
    Open(bool),
    /// The owner sets the option and closes the menu.
    Pick(usize),
}

/// Makes `trigger` open `options` under its right edge while `open`, at least `width` wide: a click on it toggles,
/// a press outside closes, and so does scrolling it out of sight. Labels become text only while open.
pub fn dropdown<T: Clone + Into<SharedString>>(
    trigger: Stateful<Div>,
    open: bool,
    options: &[T],
    current: usize,
    width: Pixels,
    on_event: impl Fn(MenuEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    let on_event = Rc::new(on_event);
    let (toggle, outside, hidden) = (on_event.clone(), on_event.clone(), on_event.clone());
    let trigger = trigger.relative().on_click(move |_, window, cx| toggle(MenuEvent::Open(!open), window, cx)).on_mouse_down_out(
        move |_, window, cx| {
            if open {
                outside(MenuEvent::Open(false), window, cx);
            }
        },
    );
    if !open {
        return trigger;
    }
    let t = tokens(cx);
    let under = Rc::new(Cell::new(Bounds::default()));
    let fitted = anchored()
        .attach_tracked(under.clone(), Anchor::BottomRight)
        .anchor(Anchor::TopRight)
        .offset(point(px(1.), px(4.)))
        .snap_to_window_with_margin(px(8.));
    let list = pop(cx).id("menu").occlude().min_w(width).max_h(px(300.)).overflow_y_scroll().p(t.u(1.)).flex().flex_col().children(
        options.iter().enumerate().map(|(at, option)| {
            let pick = on_event.clone();
            list_row(("option", at), at == current, cx)
                .flex_none()
                .h(px(30.))
                .px(t.u(2.5))
                .text_color(if at == current { t.color.accent.ink } else { t.color.text_2 })
                // Mouse down, not click: the press outside the trigger closes the list first.
                .on_mouse_down(MouseButton::Left, move |_, window, cx| pick(MenuEvent::Pick(at), window, cx))
                .child(text(Text::Tag, option.clone(), cx).truncate())
        }),
    );
    let prepaint = move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
        under.set(bounds);
        // A list left over a trigger scrolled away would still take clicks.
        if !window.content_mask().bounds.intersects(&bounds) {
            let hidden = hidden.clone();
            window.defer(cx, move |window, cx| hidden(MenuEvent::Open(false), window, cx));
        }
    };
    trigger.on_prepaint(prepaint).child(deferred(fitted.child(list)))
}
