//! The kit's keys in a headless window.

use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    AnyWindowHandle, AppContext, Context, FocusHandle, IntoElement, KeyUpEvent, Keystroke, MouseButton, MouseDownEvent, PlatformInput,
    Render, Role as Aria, ScrollHandle, TestAppContext, Window, div, point, prelude::*, px,
};
use tweak_theme::{Knobs, Overrides, resolve};

use super::{Dismiss, Dropdown, ListBox, MenuEvent, Press, bind_keys, control, navigable};

fn app() -> TestAppContext {
    let cx = TestAppContext::single();
    cx.update(|cx| {
        gpui_kit::init(cx);
        bind_keys(cx);
        crate::design::set(cx, &resolve(&Knobs::default(), &Overrides::default(), None));
    });
    cx
}

/// A window with the view `make` makes, its root focused as an app's is: keys reach no action without a focus.
fn window_of<V: Render>(cx: &mut TestAppContext, make: impl FnOnce(FocusHandle) -> V + 'static) -> AnyWindowHandle {
    cx.add_window(|window, cx| {
        let root = cx.focus_handle();
        root.focus(window, cx);
        make(root)
    })
    .into()
}

/// Each key down and up on the frame drawn, then a frame for it and one for the focus it moved after the frame.
fn press(cx: &mut TestAppContext, window: AnyWindowHandle, keys: &'static str) {
    let draw = |cx: &mut TestAppContext| {
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| window.draw(cx).clear(cx)).unwrap();
    };
    draw(cx);
    for key in keys.split(' ') {
        let keystroke = Keystroke::parse(key).unwrap();
        cx.update_window(window, |_, window, cx| {
            window.dispatch_keystroke(keystroke.clone(), cx);
            window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
        })
        .unwrap();
        draw(cx);
        draw(cx);
    }
}

/// Five 40px rows in a 100px list, in order or reversed, and a stop after it.
struct Rows {
    root: FocusHandle,
    picked: Rc<Cell<usize>>,
    reversed: Rc<Cell<bool>>,
    scroll: ScrollHandle,
    after: FocusHandle,
}

impl Render for Rows {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let order: Vec<usize> = if self.reversed.get() { (0..5).rev().collect() } else { (0..5).collect() };
        let current = order.iter().position(|&at| at == self.picked.get());
        let rows = order.into_iter().map(|at| {
            let picked = self.picked.clone();
            control(div().id(at).h(px(40.)).flex_none(), Aria::ListBoxOption, format!("Row {at}"), cx)
                .on_activate(move |_, _, _| picked.set(at))
        });
        let list = div().id("list").h(px(100.)).flex().flex_col().overflow_y_scroll().track_scroll(&self.scroll);
        navigable(div().size_full())
            .track_focus(&self.root)
            .child(ListBox::new(list, "Rows", current).rows(rows))
            .child(div().id("after").h(px(30.)).track_focus(&self.after))
    }
}

#[test]
fn a_list_is_one_stop_and_its_keys_move_the_focus_into_view() {
    let mut cx = app();
    let (picked, reversed, scroll) = (Rc::new(Cell::new(1)), Rc::new(Cell::new(false)), ScrollHandle::new());
    let after = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let window = window_of(&mut cx, {
        let (picked, reversed, scroll, after) = (picked.clone(), reversed.clone(), scroll.clone(), after.clone());
        move |root| Rows { root, picked, reversed, scroll, after }
    });
    let focused =
        |cx: &mut TestAppContext, handle: &FocusHandle| cx.update_window(window, |_, window, _| handle.is_focused(window)).unwrap();
    press(&mut cx, window, "tab down space");
    assert_eq!(picked.get(), 2, "the stop is the current row");
    press(&mut cx, window, "end");
    assert_eq!(scroll.offset().y, px(-100.), "the last row scrolled to the list's end");
    press(&mut cx, window, "up enter");
    assert_eq!(picked.get(), 3);
    press(&mut cx, window, "home");
    assert_eq!(scroll.offset().y, px(0.));
    press(&mut cx, window, "tab");
    assert!(focused(&mut cx, &after), "Tab leaves from the row the keys moved to");
    press(&mut cx, window, "shift-tab");
    reversed.set(true);
    cx.update_window(window, |_, window, _| window.refresh()).unwrap();
    press(&mut cx, window, "space");
    assert_eq!(picked.get(), 3, "the current row took the focus back and kept it through a reorder");
}

/// A select between a stop after it and a root that counts the Escapes it gets.
struct Select {
    root: FocusHandle,
    open: Rc<Cell<bool>>,
    current: Rc<Cell<usize>>,
    dismissed: Rc<Cell<usize>>,
    after: FocusHandle,
}

impl Render for Select {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (open, current, this) = (self.open.clone(), self.current.clone(), cx.weak_entity());
        let select = Dropdown::new(
            |label| div().id("select").h(px(30.)).child(label),
            "Pick",
            ["A", "B", "C"],
            current.get(),
            move |event, _, cx| {
                if let MenuEvent::Pick(at) = event {
                    current.set(at);
                }
                open.set(matches!(event, MenuEvent::Open(true)));
                this.update(cx, |_, cx| cx.notify()).ok();
            },
        )
        .open(self.open.get());
        let dismissed = self.dismissed.clone();
        navigable(div().size_full())
            .track_focus(&self.root)
            .on_action(move |_: &Dismiss, _, _| dismissed.set(dismissed.get() + 1))
            .child(select)
            .child(div().id("after").h(px(30.)).track_focus(&self.after))
    }
}

#[test]
fn an_open_select_takes_the_keys_and_gives_the_focus_back() {
    let mut cx = app();
    let (open, current, dismissed) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let after = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let window = window_of(&mut cx, {
        let (open, current, dismissed, after) = (open.clone(), current.clone(), dismissed.clone(), after.clone());
        move |root| Select { root, open, current, dismissed, after }
    });
    press(&mut cx, window, "tab down");
    assert!(open.get(), "Down opens it");
    press(&mut cx, window, "down enter");
    assert_eq!((current.get(), open.get()), (1, false), "the current option had the focus, Down moved it");
    press(&mut cx, window, "down escape");
    assert_eq!((open.get(), dismissed.get()), (false, 0), "Escape closes the list, not what is around it");
    press(&mut cx, window, "escape");
    assert_eq!(dismissed.get(), 1);
    let focused = |cx: &mut TestAppContext| cx.update_window(window, |_, window, _| after.is_focused(window)).unwrap();
    press(&mut cx, window, "down tab");
    assert!(!open.get());
    assert!(focused(&mut cx), "Tab moves on from the trigger");
    press(&mut cx, window, "shift-tab down shift-tab");
    assert!(focused(&mut cx), "Shift-Tab from the first stop wraps past the list's options");
    press(&mut cx, window, "shift-tab down");
    cx.update_window(window, |_, window, cx| {
        let right = MouseDownEvent {
            button: MouseButton::Right,
            position: point(px(5.), px(5.)),
            modifiers: Default::default(),
            click_count: 1,
            first_mouse: false,
        };
        window.dispatch_event(PlatformInput::MouseDown(right), cx);
    })
    .unwrap();
    press(&mut cx, window, "escape");
    assert_eq!((open.get(), dismissed.get()), (false, 1), "a right press on the trigger leaves Escape to the open list");
}
