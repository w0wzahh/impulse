//! The form controls' keys in a headless window.

use std::{cell::Cell, rc::Rc};

use gpui_kit::{AppContext, Context, Entity, FocusHandle, IntoElement, Render, Window, component::input::InputState, div, prelude::*};

use super::{Check, checkbox, number_input, radio_group};
use crate::{
    testing::{app, press, window_of},
    widgets::{Press, navigable},
};

/// A checkbox that counts its presses.
struct Box {
    root: FocusHandle,
    on: Rc<Cell<bool>>,
}

impl Render for Box {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (on, this) = (self.on.clone(), cx.weak_entity());
        let flip = self.on.clone();
        navigable(div().size_full()).track_focus(&self.root).child(checkbox("box", "Box", on.get(), cx).on_press(move |_, _, cx| {
            flip.set(!flip.get());
            this.update(cx, |_, cx| cx.notify()).ok();
        }))
    }
}

#[test]
fn a_checkbox_is_a_tab_stop_that_space_and_enter_press() {
    let mut cx = app();
    let on = Rc::new(Cell::new(false));
    let window = window_of(&mut cx, {
        let on = on.clone();
        move |root| Box { root, on }
    });
    press(&mut cx, window, "tab space");
    assert!(on.get());
    press(&mut cx, window, "enter");
    assert!(!on.get());
}

#[test]
fn a_bool_is_a_checkbox_state() {
    assert_eq!((Check::from(true), Check::from(false)), (Check::On, Check::Off));
}

/// A vertical radio group of three, in an app that keeps the pick.
struct Radios {
    root: FocusHandle,
    picked: Rc<Cell<usize>>,
}

impl Render for Radios {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (picked, this) = (self.picked.clone(), cx.weak_entity());
        let group = radio_group("radios", "Pick", ["A", "B", "C"], self.picked.get(), move |at, _, cx| {
            picked.set(at);
            this.update(cx, |_, cx| cx.notify()).ok();
        });
        navigable(div().size_full()).track_focus(&self.root).child(group)
    }
}

#[test]
fn a_radio_group_is_one_stop_and_its_arrows_pick_and_move_the_focus() {
    let mut cx = app();
    let picked = Rc::new(Cell::new(1));
    let window = window_of(&mut cx, {
        let picked = picked.clone();
        move |root| Radios { root, picked }
    });
    press(&mut cx, window, "tab down");
    assert_eq!(picked.get(), 2, "the stop was the current option, Down moved on");
    press(&mut cx, window, "up up");
    assert_eq!(picked.get(), 0);
    press(&mut cx, window, "end");
    assert_eq!(picked.get(), 2);
    press(&mut cx, window, "home down");
    assert_eq!(picked.get(), 1, "the focus went with the pick");
}

/// A number field from 0 to 5, at 3.
struct Number {
    root: FocusHandle,
    state: Entity<InputState>,
}

impl Render for Number {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        navigable(div().size_full()).track_focus(&self.root).child(number_input(&self.state, "Count", cx))
    }
}

#[test]
fn a_number_input_steps_with_the_arrows_and_stays_in_its_range() {
    let mut cx = app();
    let window = cx.add_window(|window, cx| {
        let root = cx.focus_handle();
        root.focus(window, cx);
        let state = cx.new(|cx| InputState::new(window, cx).step(1.).min(0.).max(5.).default_value("3"));
        Number { root, state }
    });
    let value = |cx: &mut gpui_kit::TestAppContext| window.read_with(cx, |view, cx| view.state.read(cx).value().to_string()).unwrap();
    press(&mut cx, window.into(), "tab up");
    assert_eq!(value(&mut cx), "4");
    press(&mut cx, window.into(), "up up up");
    assert_eq!(value(&mut cx), "5", "no step past the max");
    press(&mut cx, window.into(), "down down");
    assert_eq!(value(&mut cx), "3");
}

/// A number field between two stops.
struct Between {
    root: FocusHandle,
    state: Entity<InputState>,
    before: FocusHandle,
    after: FocusHandle,
}

impl Render for Between {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        navigable(div().size_full())
            .track_focus(&self.root)
            .child(div().id("before").h(gpui_kit::px(30.)).track_focus(&self.before))
            .child(number_input(&self.state, "Count", cx))
            .child(div().id("after").h(gpui_kit::px(30.)).track_focus(&self.after))
    }
}

#[test]
fn shift_tab_leaves_a_number_input_backwards() {
    let mut cx = app();
    let (before, after) = cx.update(|cx| (cx.focus_handle().tab_stop(true), cx.focus_handle().tab_stop(true)));
    let window = cx.add_window({
        let (before, after) = (before.clone(), after.clone());
        move |window, cx| {
            let root = cx.focus_handle();
            root.focus(window, cx);
            let state = cx.new(|cx| InputState::new(window, cx).step(1.));
            Between { root, state, before, after }
        }
    });
    press(&mut cx, window.into(), "tab tab tab");
    assert!(cx.update_window(window.into(), |_, w, _| after.is_focused(w)).unwrap(), "forwards: before, the field, after");
    press(&mut cx, window.into(), "shift-tab");
    assert!(cx.update_window(window.into(), |_, w, _| !before.is_focused(w) && !after.is_focused(w)).unwrap(), "back into the field");
    press(&mut cx, window.into(), "shift-tab");
    assert!(cx.update_window(window.into(), |_, w, _| before.is_focused(w)).unwrap(), "and out of it");
}
