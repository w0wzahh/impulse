//! The form controls' keys in a headless window.

use std::{cell::Cell, rc::Rc};

use gpui_kit::{Context, FocusHandle, IntoElement, Render, Window, div, prelude::*};

use super::{Check, checkbox};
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
