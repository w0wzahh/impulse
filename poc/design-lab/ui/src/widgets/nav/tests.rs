//! The tabs' keys in a headless window.

use std::{cell::Cell, rc::Rc};

use gpui_kit::{Context, FocusHandle, IntoElement, Render, Window, div, prelude::*};

use super::tabs;
use crate::{
    testing::{app, press, window_of},
    widgets::navigable,
};

/// Three tabs in an app that keeps the pick.
struct Strip {
    root: FocusHandle,
    picked: Rc<Cell<usize>>,
}

impl Render for Strip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (picked, this) = (self.picked.clone(), cx.weak_entity());
        let strip = tabs("tabs", "Pages", ["A", "B", "C"], self.picked.get(), move |at, _, cx| {
            picked.set(at);
            this.update(cx, |_, cx| cx.notify()).ok();
        });
        navigable(div().size_full()).track_focus(&self.root).child(strip)
    }
}

#[test]
fn the_tabs_are_one_stop_and_the_arrows_pick_and_move_the_focus() {
    let mut cx = app();
    let picked = Rc::new(Cell::new(0));
    let window = window_of(&mut cx, {
        let picked = picked.clone();
        move |root| Strip { root, picked }
    });
    press(&mut cx, window, "tab right");
    assert_eq!(picked.get(), 1);
    press(&mut cx, window, "end");
    assert_eq!(picked.get(), 2);
    press(&mut cx, window, "right");
    assert_eq!(picked.get(), 2, "the last tab has no next");
    press(&mut cx, window, "left");
    assert_eq!(picked.get(), 1, "the focus was on the last tab");
}
